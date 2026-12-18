pub(crate) fn compound(name: &str, data: &[u8]) -> Vec<u8> {
    compound_streams(&[(name, data)])
}

pub(crate) fn compound_streams(streams: &[(&str, &[u8])]) -> Vec<u8> {
    const SECTOR: usize = 512;
    const MINI: usize = 64;
    const CUTOFF: usize = 4096;
    const END: u32 = 0xFFFF_FFFE;
    const FREE: u32 = 0xFFFF_FFFF;
    const FAT_SECTOR: u32 = 0xFFFF_FFFD;
    let index = |value: usize| u32::try_from(value).unwrap();
    let mut mini_stream = Vec::new();
    let mut mini_fat: Vec<u32> = Vec::new();
    let mut regular = Vec::new();
    let mut placed = Vec::new();
    for (_, data) in streams {
        let small = data.len() < CUTOFF;
        let unit = if small { MINI } else { SECTOR };
        let count = data.len().div_ceil(unit).max(1);
        let mut padded = data.to_vec();
        padded.resize(count * unit, 0);
        if small {
            let start = mini_fat.len();
            mini_fat.extend((0..count).map(|step| {
                if step + 1 == count {
                    END
                } else {
                    index(start + step + 1)
                }
            }));
            mini_stream.extend(padded);
            placed.push((true, start, count));
        } else {
            placed.push((false, regular.len() / SECTOR, count));
            regular.extend(padded);
        }
    }
    let mut storages: Vec<String> = Vec::new();
    for (name, _) in streams {
        let parts: Vec<&str> = name.split('/').collect();
        for depth in 1..parts.len() {
            let path = parts[..depth].join("/");
            if !storages.contains(&path) {
                storages.push(path);
            }
        }
    }
    let directory = (streams.len() + storages.len() + 1).div_ceil(SECTOR / 128);
    let mini_fat_sectors = (mini_fat.len() * 4).div_ceil(SECTOR);
    let mini_sectors = mini_stream.len().div_ceil(SECTOR);
    let regular_sectors = regular.len() / SECTOR;
    let rest = directory + mini_fat_sectors + mini_sectors + regular_sectors;
    let mut fat_sectors = 1;
    while fat_sectors * (SECTOR / 4) < fat_sectors + rest {
        fat_sectors += 1;
    }
    let first_directory = fat_sectors;
    let first_mini_fat = first_directory + directory;
    let first_mini = first_mini_fat + mini_fat_sectors;
    let first_regular = first_mini + mini_sectors;
    let mut fat = vec![FREE; fat_sectors * SECTOR / 4];
    fat[..fat_sectors].fill(FAT_SECTOR);
    let chain = |fat: &mut Vec<u32>, start: usize, count: usize| {
        for step in 0..count {
            fat[start + step] = if step + 1 == count {
                END
            } else {
                index(start + step + 1)
            };
        }
    };
    chain(&mut fat, first_directory, directory);
    chain(&mut fat, first_mini_fat, mini_fat_sectors);
    chain(&mut fat, first_mini, mini_sectors);
    for (small, start, count) in &placed {
        if !small {
            chain(&mut fat, first_regular + start, *count);
        }
    }
    let mut file = vec![0u8; SECTOR];
    file[..8].copy_from_slice(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]);
    let put = |file: &mut Vec<u8>, at: usize, value: u32| {
        file[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    file[0x18..0x1A].copy_from_slice(&0x3Eu16.to_le_bytes());
    file[0x1A..0x1C].copy_from_slice(&3u16.to_le_bytes());
    file[0x1C..0x1E].copy_from_slice(&0xFFFEu16.to_le_bytes());
    file[0x1E..0x20].copy_from_slice(&9u16.to_le_bytes());
    file[0x20..0x22].copy_from_slice(&6u16.to_le_bytes());
    put(&mut file, 0x2C, index(fat_sectors));
    put(&mut file, 0x30, index(first_directory));
    put(&mut file, 0x38, index(CUTOFF));
    put(
        &mut file,
        0x3C,
        if mini_fat_sectors > 0 {
            index(first_mini_fat)
        } else {
            END
        },
    );
    put(&mut file, 0x40, index(mini_fat_sectors));
    put(&mut file, 0x44, END);
    for slot in 0..109 {
        let value = if slot < fat_sectors {
            index(slot)
        } else {
            FREE
        };
        put(&mut file, 0x4C + slot * 4, value);
    }
    for value in fat {
        file.extend_from_slice(&value.to_le_bytes());
    }
    let entry = |name: &str, kind: u8, start: u32, size: usize| {
        let mut entry = vec![0u8; 128];
        let units: Vec<u16> = name.encode_utf16().chain([0]).collect();
        for (index, unit) in units.iter().enumerate() {
            entry[index * 2..index * 2 + 2].copy_from_slice(&unit.to_le_bytes());
        }
        entry[0x40..0x42].copy_from_slice(&u16::try_from(units.len() * 2).unwrap().to_le_bytes());
        entry[0x42] = kind;
        entry[0x44..0x50].fill(0xFF);
        entry[0x74..0x78].copy_from_slice(&start.to_le_bytes());
        entry[0x78..0x7C].copy_from_slice(&u32::try_from(size).unwrap().to_le_bytes());
        entry
    };
    let entries = entry(
        "Root Entry",
        5,
        if mini_sectors > 0 {
            index(first_mini)
        } else {
            END
        },
        mini_stream.len(),
    );
    let mut tree: Vec<Vec<u8>> = vec![entries];
    let mut paths: Vec<String> = vec![String::new()];
    let mut last_child: Vec<Option<usize>> = vec![None];
    let mut attach = |tree: &mut Vec<Vec<u8>>,
                      paths: &mut Vec<String>,
                      path: &str,
                      item: Vec<u8>| {
        let parent_path = path.rsplit_once('/').map_or("", |(parent, _)| parent);
        let parent = paths.iter().position(|known| known == parent_path).unwrap();
        let at = tree.len();
        match last_child[parent] {
            Some(previous) => tree[previous][0x48..0x4C].copy_from_slice(&index(at).to_le_bytes()),
            None => tree[parent][0x4C..0x50].copy_from_slice(&index(at).to_le_bytes()),
        }
        last_child[parent] = Some(at);
        last_child.push(None);
        tree.push(item);
        paths.push(path.to_string());
    };
    for storage in &storages {
        let name = storage.rsplit('/').next().unwrap();
        attach(&mut tree, &mut paths, storage, entry(name, 1, 0, 0));
    }
    for ((name, data), (small, start, _)) in streams.iter().zip(&placed) {
        let start = if *small {
            index(*start)
        } else {
            index(first_regular + start)
        };
        let leaf = name.rsplit('/').next().unwrap();
        attach(
            &mut tree,
            &mut paths,
            name,
            entry(leaf, 2, start, data.len()),
        );
    }
    let mut entries: Vec<u8> = tree.concat();
    entries.resize(directory * SECTOR, 0);
    file.extend(entries);
    let mut mini_fat_bytes: Vec<u8> = mini_fat
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();
    mini_fat_bytes.resize(mini_fat_sectors * SECTOR, 0xFF);
    file.extend(mini_fat_bytes);
    mini_stream.resize(mini_sectors * SECTOR, 0);
    file.extend(mini_stream);
    file.extend(regular);
    file
}
