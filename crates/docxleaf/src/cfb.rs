const SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
const HEADER_DIFAT: usize = 109;
const END_OF_CHAIN: u32 = 0xFFFF_FFFE;
const MINI_SECTOR: usize = 64;
const ENTRY: usize = 128;
const STREAM: u8 = 2;
const ROOT: u8 = 5;

#[cfg(test)]
thread_local! {
    static WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) fn is_compound(bytes: &[u8]) -> bool {
    bytes.starts_with(&SIGNATURE)
}

pub(crate) fn stream_size(bytes: &[u8], name: &str) -> Option<u64> {
    let file = File::open(bytes)?;
    let directory = file.chain_bytes(file.first_directory, usize::MAX)?;
    let index = root_stream(&directory, name)?;
    Entry::of(&directory.as_chunks::<ENTRY>().0[index]).map(|entry| entry.size)
}

pub(crate) fn stream(bytes: &[u8], name: &str, max_bytes: usize) -> Option<Vec<u8>> {
    let file = File::open(bytes)?;
    let directory = file.chain_bytes(file.first_directory, usize::MAX)?;
    let entries = directory.as_chunks::<ENTRY>().0;
    let root = entries
        .first()
        .filter(|entry| entry.get(0x42) == Some(&ROOT))
        .and_then(|entry| Entry::of(entry));
    let found = Entry::of(&entries[root_stream(&directory, name)?])?;
    let size = usize::try_from(found.size).ok()?;
    if size > max_bytes {
        return None;
    }
    let mut data = if size < file.mini_cutoff {
        let root = root?;
        let mini_stream = file.chain_bytes(root.start, usize::try_from(root.size).ok()?)?;
        let mini_fat = file.chain_bytes(file.first_mini_fat, usize::MAX)?;
        let mini_fat: Vec<u32> = mini_fat
            .as_chunks::<4>()
            .0
            .iter()
            .map(|word| u32::from_le_bytes(*word))
            .collect();
        let mut data = Vec::with_capacity(size);
        for sector in walk(&mini_fat, found.start, mini_stream.len() / MINI_SECTOR)? {
            let start = usize::try_from(sector).ok()?.checked_mul(MINI_SECTOR)?;
            data.extend_from_slice(mini_stream.get(start..start.checked_add(MINI_SECTOR)?)?);
            if data.len() >= size {
                break;
            }
        }
        data
    } else {
        file.chain_bytes(found.start, size)?
    };
    if data.len() < size {
        return None;
    }
    data.truncate(size);
    Some(data)
}

fn root_stream(directory: &[u8], name: &str) -> Option<usize> {
    let entries = directory.as_chunks::<ENTRY>().0;
    let root = entries
        .first()
        .filter(|entry| entry.get(0x42) == Some(&ROOT))?;
    let mut pending = vec![u32_at(root, 0x4C)?];
    let mut seen = vec![false; entries.len()];
    while let Some(index) = pending.pop() {
        let Some(index) = usize::try_from(index)
            .ok()
            .filter(|index| *index < entries.len())
        else {
            continue;
        };
        if std::mem::replace(&mut seen[index], true) {
            continue;
        }
        let entry = &entries[index];
        if entry.get(0x42) == Some(&STREAM) && entry_name(entry).eq_ignore_ascii_case(name) {
            return Some(index);
        }
        pending.extend(
            [u32_at(entry, 0x44), u32_at(entry, 0x48)]
                .into_iter()
                .flatten(),
        );
    }
    None
}

struct Entry {
    start: u32,
    size: u64,
}

impl Entry {
    fn of(entry: &[u8]) -> Option<Self> {
        Some(Self {
            start: u32_at(entry, 0x74)?,
            size: u64::from(u32_at(entry, 0x78)?),
        })
    }
}

fn entry_name(entry: &[u8]) -> String {
    let length = entry
        .get(0x40..0x42)
        .map_or(0, |bytes| {
            usize::from(u16::from_le_bytes([bytes[0], bytes[1]]))
        })
        .min(64);
    let units: Vec<u16> = entry
        .get(..length)
        .unwrap_or_default()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .take_while(|unit| *unit != 0)
        .collect();
    String::from_utf16_lossy(&units)
}

struct File<'b> {
    bytes: &'b [u8],
    sector: usize,
    fat: Vec<u32>,
    first_directory: u32,
    first_mini_fat: u32,
    mini_cutoff: usize,
}

impl<'b> File<'b> {
    fn open(bytes: &'b [u8]) -> Option<Self> {
        if !is_compound(bytes) {
            return None;
        }
        let shift = u16::from_le_bytes([*bytes.get(0x1E)?, *bytes.get(0x1F)?]);
        if !matches!(shift, 9 | 12) {
            return None;
        }
        let sector = 1usize << shift;
        let sectors = bytes.len() / sector;
        let mut fat_sectors: Vec<u32> = Vec::new();
        for index in 0..HEADER_DIFAT {
            let value = u32_at(bytes, 0x4C + index * 4)?;
            if value >= END_OF_CHAIN {
                break;
            }
            fat_sectors.push(value);
        }
        let mut next = u32_at(bytes, 0x44)?;
        let mut steps = 0usize;
        while next < END_OF_CHAIN && steps <= sectors {
            steps += 1;
            let block = sector_bytes(bytes, sector, next)?;
            let words = sector / 4;
            for index in 0..words - 1 {
                let value = u32_at(block, index * 4)?;
                if value < END_OF_CHAIN {
                    fat_sectors.push(value);
                }
            }
            next = u32_at(block, (words - 1) * 4)?;
        }
        fat_sectors.truncate(sectors);
        let mut fat = Vec::with_capacity(fat_sectors.len() * sector / 4);
        for index in fat_sectors {
            let block = sector_bytes(bytes, sector, index)?;
            fat.extend(
                block
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|word| u32::from_le_bytes(*word)),
            );
        }
        Some(Self {
            bytes,
            sector,
            fat,
            first_directory: u32_at(bytes, 0x30)?,
            first_mini_fat: u32_at(bytes, 0x3C)?,
            mini_cutoff: usize::try_from(u32_at(bytes, 0x38)?).ok()?,
        })
    }

    fn chain_bytes(&self, start: u32, limit: usize) -> Option<Vec<u8>> {
        let mut data = Vec::new();
        for index in walk(&self.fat, start, self.bytes.len() / self.sector)? {
            data.extend_from_slice(sector_bytes(self.bytes, self.sector, index)?);
            if data.len() >= limit {
                break;
            }
        }
        Some(data)
    }
}

fn walk(table: &[u32], start: u32, max_steps: usize) -> Option<Vec<u32>> {
    let mut seen = vec![false; table.len().min(max_steps)];
    let mut chain = Vec::new();
    let mut current = start;
    while current < END_OF_CHAIN {
        let index = usize::try_from(current).ok()?;
        let visited = seen.get_mut(index)?;
        if *visited {
            return None;
        }
        *visited = true;
        chain.push(current);
        current = table[index];
    }
    Some(chain)
}

fn sector_bytes(bytes: &[u8], sector: usize, index: u32) -> Option<&[u8]> {
    #[cfg(test)]
    WORK.with(|work| work.set(work.get() + 1));
    let start = usize::try_from(index)
        .ok()?
        .checked_add(1)?
        .checked_mul(sector)?;
    bytes.get(start..start.checked_add(sector)?)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let word = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes([word[0], word[1], word[2], word[3]]))
}

#[cfg(test)]
#[path = "cfb.test.rs"]
mod tests;
