const MAX_LETTER_REPEAT: u32 = 26;
const MAX_ENCLOSED: u32 = 20;

const GANADA: [char; 14] = [
    '가', '나', '다', '라', '마', '바', '사', '아', '자', '차', '카', '타', '파', '하',
];
const CHOSUNG: [char; 14] = [
    'ㄱ', 'ㄴ', 'ㄷ', 'ㄹ', 'ㅁ', 'ㅂ', 'ㅅ', 'ㅇ', 'ㅈ', 'ㅊ', 'ㅋ', 'ㅌ', 'ㅍ', 'ㅎ',
];
const AIUEO: &str = "ｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜｦﾝ";
const AIUEO_FULL_WIDTH: &str =
    "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲン";
const IROHA: &str = "ｲﾛﾊﾆﾎﾍﾄﾁﾘﾇﾙｦﾜｶﾖﾀﾚｿﾂﾈﾅﾗﾑｳヰﾉｵｸﾔﾏｹﾌｺｴﾃｱｻｷﾕﾒﾐｼヱﾋﾓｾｽﾝ";
const IROHA_FULL_WIDTH: &str = "イロハニホヘトチリヌルヲワカヨタレソツネナラムウヰノオクヤマケフコエテアサキユメミシヱヒモセスン";
const HEAVENLY_STEMS: &str = "甲乙丙丁戊己庚辛壬癸";
const EARTHLY_BRANCHES: &str = "子丑寅卯辰巳午未申酉戌亥";
const RUSSIAN: &str = "абвгдежзиклмнопрстуфхцчшщыэюя";
const HEBREW: &str = "אבגדהוזחטיכלמנסעפצקרשת";
const ARABIC_ALPHA: &str = "أبتثجحخدذرزسشصضطظعغفقكلمنهوي";
const ARABIC_ABJAD: &str = "أبجدهوزحطيكلمنسعفصقرشتثخذضظغ";
const HINDI_VOWELS: &str = "कखगघङचछजझञटठडढणतथदधनपफबभमयरलवशषसह";
const TURKISH: &str = "abcçdefgğhıijklmnoöprsştuüvyz";
const BULGARIAN: &str = "абвгдежзийклмнопрстуфхцчшщъюя";
const GREEK_UNITS: [&str; 10] = ["", "α", "β", "γ", "δ", "ε", "στ", "ζ", "η", "θ"];
const GREEK_TENS: [&str; 10] = ["", "ι", "κ", "λ", "μ", "ν", "ξ", "ο", "π", "ϟ"];
const GREEK_HUNDREDS: [&str; 10] = ["", "ρ", "σ", "τ", "υ", "φ", "χ", "ψ", "ω", "ϡ"];
const CUSTOM_FORMATS: [(&str, &str); 26] = [
    ("ｱ,ｲ,ｳ", "aiueo"),
    ("ア,イ,ウ", "aiueoFullWidth"),
    ("ｲ,ﾛ,ﾊ", "iroha"),
    ("イ,ロ,ハ", "irohaFullWidth"),
    ("*,†,‡", "chicago"),
    ("One,Two,Three", "cardinalText"),
    ("First,Second,Third", "ordinalText"),
    ("1st,2nd,3rd", "ordinal"),
    ("１,２,３", "decimalFullWidth"),
    ("01,02,03", "decimalZero"),
    ("001,002,003", "decimalZero3"),
    ("0001,0002,0003", "decimalZero4"),
    ("00001,00002,00003", "decimalZero5"),
    ("①,②,③", "decimalEnclosedCircle"),
    ("⒈,⒉,⒊", "decimalEnclosedFullstop"),
    ("⑴,⑵,⑶", "decimalEnclosedParen"),
    ("가,나,다", "ganada"),
    ("ㄱ,ㄴ,ㄷ", "chosung"),
    ("а,б,в", "russianLower"),
    ("А,Б,В", "russianUpper"),
    ("α,β,γ", "greekLower"),
    ("Α,Β,Γ", "greekUpper"),
    ("a,ç,ğ", "turkishLower"),
    ("A,Ç,Ğ", "turkishUpper"),
    ("а,й,к", "bulgarianLower"),
    ("А,Й,К", "bulgarianUpper"),
];
const THAI_LETTERS: &str = "กขคงจฉชซฌญฎฏฐฑฒณดตถทธนบปผฝพฟภมยรฤลฦวศษสหฬอฮ";

#[derive(PartialEq, Eq)]
enum OmitOne {
    Never,
    BeforeLeadingTen,
    BeforeUnits,
    BeforeUnitsAndMyriad,
}

struct Counting {
    digits: [&'static str; 10],
    units: [&'static str; 4],
    myriads: [&'static str; 2],
    omit_one: OmitOne,
    zero: Option<&'static str>,
}

const CHINESE: Counting = Counting {
    digits: ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"],
    units: ["", "十", "百", "千"],
    myriads: ["万", "亿"],
    omit_one: OmitOne::BeforeLeadingTen,
    zero: Some("零"),
};
const TAIWANESE: Counting = Counting {
    myriads: ["萬", "億"],
    ..CHINESE
};
const JAPANESE: Counting = Counting {
    myriads: ["万", "億"],
    omit_one: OmitOne::BeforeUnits,
    zero: None,
    ..CHINESE
};
const KOREAN: Counting = Counting {
    digits: ["", "일", "이", "삼", "사", "오", "육", "칠", "팔", "구"],
    units: ["", "십", "백", "천"],
    myriads: ["만", "억"],
    omit_one: OmitOne::BeforeUnitsAndMyriad,
    zero: None,
};
const LEGAL_TRADITIONAL: Counting = Counting {
    digits: ["", "壹", "貳", "參", "肆", "伍", "陸", "柒", "捌", "玖"],
    units: ["", "拾", "佰", "仟"],
    myriads: ["萬", "億"],
    omit_one: OmitOne::Never,
    zero: Some("零"),
};
const LEGAL_SIMPLIFIED: Counting = Counting {
    digits: ["", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖"],
    myriads: ["万", "亿"],
    ..LEGAL_TRADITIONAL
};

const ONES: [&str; 20] = [
    "",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];
const TENS: [&str; 10] = [
    "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];
const KOREAN_NATIVE_ONES: [&str; 10] = [
    "", "하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉",
];
const KOREAN_NATIVE_TENS: [&str; 10] = [
    "", "열", "스물", "서른", "마흔", "쉰", "예순", "일흔", "여든", "아흔",
];

pub(crate) fn format_number(format: &str, number: u32) -> String {
    let decimal = || number.to_string();
    let text = match format {
        "decimalZero" if number < 10 => Some(format!("0{number}")),
        "upperRoman" => roman(number).map(|text| text.to_uppercase()),
        "lowerRoman" => roman(number),
        "upperLetter" => letters(number).map(|text| text.to_uppercase()),
        "lowerLetter" => letters(number),
        "ordinal" => Some(format!("{number}{}", ordinal_suffix(number))),
        "cardinalText" => english(number, false),
        "ordinalText" => english(number, true),
        "hex" => Some(format!("{number:X}")),
        "chicago" => repeated("*†‡§", number),
        "decimalFullWidth" | "decimalFullWidth2" => digits("０１２３４５６７８９", number),
        "hindiNumbers" => digits("०१२३४५६७८९", number),
        "thaiNumbers" => digits("๐๑๒๓๔๕๖๗๘๙", number),
        "ideographDigital" => digits("〇一二三四五六七八九", number),
        "taiwaneseDigital" => digits("○一二三四五六七八九", number),
        "koreanDigital" => digits("영일이삼사오육칠팔구", number),
        "koreanDigital2" => digits("零一二三四五六七八九", number),
        "decimalEnclosedCircle" | "decimalEnclosedCircleChinese" => enclosed(0x2460, number),
        "decimalEnclosedFullstop" => enclosed(0x2488, number),
        "decimalEnclosedParen" => enclosed(0x2474, number),
        "ideographEnclosedCircle" => in_table("㈠㈡㈢㈣㈤㈥㈦㈧㈨㈩", number),
        "ideographTraditional" => in_table(HEAVENLY_STEMS, number),
        "ideographZodiac" => in_table(EARTHLY_BRANCHES, number),
        "ideographZodiacTraditional" => sexagenary(number),
        "ganada" => cycle(&GANADA, number).map(String::from),
        "chosung" => cycle(&CHOSUNG, number).map(String::from),
        "aiueo" => cycled(AIUEO, number),
        "aiueoFullWidth" => cycled(AIUEO_FULL_WIDTH, number),
        "iroha" => cycled(IROHA, number),
        "irohaFullWidth" => cycled(IROHA_FULL_WIDTH, number),
        "russianLower" => repeated(RUSSIAN, number),
        "russianUpper" => repeated(RUSSIAN, number).map(|text| text.to_uppercase()),
        "hebrew2" => repeated(HEBREW, number),
        "arabicAlpha" => repeated(ARABIC_ALPHA, number),
        "arabicAbjad" => repeated(ARABIC_ABJAD, number),
        "hindiVowels" => repeated(HINDI_VOWELS, number),
        "thaiLetters" => repeated(THAI_LETTERS, number),
        "hebrew1" => hebrew_numeral(number),
        "chineseCountingThousand" => counting(&CHINESE, number),
        "taiwaneseCountingThousand" => counting(&TAIWANESE, number),
        "chineseCounting" if number < 100 => counting(&CHINESE, number),
        "taiwaneseCounting" if number < 100 => counting(&TAIWANESE, number),
        "chineseCounting" | "taiwaneseCounting" => digits("○一二三四五六七八九", number),
        "japaneseCounting" => counting(&JAPANESE, number),
        "koreanCounting" => counting(&KOREAN, number),
        "koreanLegal" if number < 100 => korean_native(number),
        "koreanLegal" => counting(&KOREAN, number),
        "ideographLegalTraditional" => counting(&LEGAL_TRADITIONAL, number),
        "chineseLegalSimplified" => counting(&LEGAL_SIMPLIFIED, number),
        "decimalZero3" => Some(format!("{number:03}")),
        "decimalZero4" => Some(format!("{number:04}")),
        "decimalZero5" => Some(format!("{number:05}")),
        "greekLower" => greek(number),
        "greekUpper" => greek(number).map(|text| text.to_uppercase()),
        "turkishLower" => repeated(TURKISH, number),
        "turkishUpper" => repeated(TURKISH, number).map(|text| turkish_upper(&text)),
        "bulgarianLower" => repeated(BULGARIAN, number),
        "bulgarianUpper" => repeated(BULGARIAN, number).map(|text| text.to_uppercase()),
        "numberInDash" => Some(format!("- {number} -")),
        "none" => Some(String::new()),
        _ => None,
    };
    text.unwrap_or_else(decimal)
}

pub(super) fn custom_format(format: &str) -> Option<&'static str> {
    let items: Vec<&str> = format
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty() && *item != "...")
        .take(3)
        .collect();
    let key = items.join(",");
    CUSTOM_FORMATS
        .iter()
        .find(|(pattern, _)| *pattern == key)
        .map(|(_, name)| *name)
}

fn greek(number: u32) -> Option<String> {
    if number == 0 {
        return None;
    }
    let number = number.checked_sub(1)?.checked_rem(9999)?.checked_add(1)?;
    let mut text = String::new();
    let thousands = usize::try_from(number.checked_div(1000)?).ok()?;
    if thousands > 0 {
        text.push(',');
        text.push_str(GREEK_UNITS.get(thousands)?);
    }
    let digit = |scale: u32| usize::try_from(number.checked_div(scale)?.checked_rem(10)?).ok();
    text.push_str(GREEK_HUNDREDS.get(digit(100)?)?);
    text.push_str(GREEK_TENS.get(digit(10)?)?);
    text.push_str(GREEK_UNITS.get(digit(1)?)?);
    Some(text)
}

fn turkish_upper(text: &str) -> String {
    text.chars()
        .map(|letter| match letter {
            'i' => 'İ',
            'ı' => 'I',
            other => other.to_uppercase().next().unwrap_or(other),
        })
        .collect()
}

fn cycle(table: &[char], number: u32) -> Option<char> {
    let offset = usize::try_from(number.checked_sub(1)?).ok()?;
    table.get(offset.checked_rem(table.len())?).copied()
}

fn cycled(table: &str, number: u32) -> Option<String> {
    let table: Vec<char> = table.chars().collect();
    cycle(&table, number).map(String::from)
}

fn in_table(table: &str, number: u32) -> Option<String> {
    let offset = usize::try_from(number.checked_sub(1)?).ok()?;
    table.chars().nth(offset).map(String::from)
}

fn repeated(table: &str, number: u32) -> Option<String> {
    let table: Vec<char> = table.chars().collect();
    let size = u32::try_from(table.len()).ok()?;
    let offset = number.checked_sub(1)?;
    let repeat = offset.checked_div(size)?.saturating_add(1);
    if repeat > MAX_LETTER_REPEAT {
        return None;
    }
    let letter = *table.get(usize::try_from(offset.checked_rem(size)?).ok()?)?;
    Some(std::iter::repeat_n(letter, usize::try_from(repeat).ok()?).collect())
}

fn digits(table: &str, number: u32) -> Option<String> {
    let table: Vec<char> = table.chars().collect();
    number
        .to_string()
        .chars()
        .map(|digit| {
            let index = usize::try_from(digit.to_digit(10)?).ok()?;
            table.get(index).copied()
        })
        .collect()
}

fn enclosed(first: u32, number: u32) -> Option<String> {
    if !(1..=MAX_ENCLOSED).contains(&number) {
        return None;
    }
    char::from_u32(first.checked_add(number)?.checked_sub(1)?).map(String::from)
}

fn sexagenary(number: u32) -> Option<String> {
    if !(1..=60).contains(&number) {
        return None;
    }
    let offset = usize::try_from(number.checked_sub(1)?).ok()?;
    let stem = HEAVENLY_STEMS.chars().nth(offset.checked_rem(10)?)?;
    let branch = EARTHLY_BRANCHES.chars().nth(offset.checked_rem(12)?)?;
    Some([stem, branch].iter().collect())
}

fn counting(system: &Counting, number: u32) -> Option<String> {
    if number == 0 {
        return None;
    }
    let mut text = String::new();
    let mut rest = number;
    for (index, myriad) in system.myriads.iter().enumerate().rev() {
        let scale = 10_000_u32.checked_pow(u32::try_from(index).ok()?.checked_add(1)?)?;
        let high = rest.checked_div(scale)?;
        rest = rest.checked_rem(scale)?;
        if high == 0 {
            continue;
        }
        let bare = high == 1 && index == 0 && system.omit_one == OmitOne::BeforeUnitsAndMyriad;
        if !bare {
            group(system, high, &mut text)?;
        }
        text.push_str(myriad);
    }
    group(system, rest, &mut text)?;
    Some(text)
}

fn group(system: &Counting, number: u32, text: &mut String) -> Option<()> {
    let mut gap = false;
    for (place, unit) in system.units.iter().enumerate().rev() {
        let scale = 10_u32.checked_pow(u32::try_from(place).ok()?)?;
        let digit = usize::try_from(number.checked_div(scale)?.checked_rem(10)?).ok()?;
        if digit == 0 {
            gap = gap || !text.is_empty();
            continue;
        }
        if gap && let Some(zero) = system.zero {
            text.push_str(zero);
        }
        gap = false;
        let omit = digit == 1
            && place > 0
            && match system.omit_one {
                OmitOne::Never => false,
                OmitOne::BeforeLeadingTen => place == 1 && text.is_empty(),
                OmitOne::BeforeUnits | OmitOne::BeforeUnitsAndMyriad => true,
            };
        if !omit {
            text.push_str(system.digits.get(digit)?);
        }
        text.push_str(unit);
    }
    Some(())
}

fn korean_native(number: u32) -> Option<String> {
    let tens = usize::try_from(number.checked_div(10)?).ok()?;
    let ones = usize::try_from(number.checked_rem(10)?).ok()?;
    let text = [
        *KOREAN_NATIVE_TENS.get(tens)?,
        *KOREAN_NATIVE_ONES.get(ones)?,
    ]
    .concat();
    (!text.is_empty()).then_some(text)
}

fn hebrew_numeral(number: u32) -> Option<String> {
    if !(1..=999).contains(&number) {
        return None;
    }
    const HUNDREDS: [&str; 10] = ["", "ק", "ר", "ש", "ת", "תק", "תר", "תש", "תת", "תתק"];
    const TENS: [&str; 10] = ["", "י", "כ", "ל", "מ", "נ", "ס", "ע", "פ", "צ"];
    const ONES: [&str; 10] = ["", "א", "ב", "ג", "ד", "ה", "ו", "ז", "ח", "ט"];
    let hundreds = usize::try_from(number.checked_div(100)?).ok()?;
    let rest = number.checked_rem(100)?;
    let tail = match rest {
        15 => "טו".to_string(),
        16 => "טז".to_string(),
        _ => {
            let tens = usize::try_from(rest.checked_div(10)?).ok()?;
            let ones = usize::try_from(rest.checked_rem(10)?).ok()?;
            [*TENS.get(tens)?, *ONES.get(ones)?].concat()
        }
    };
    Some([*HUNDREDS.get(hundreds)?, tail.as_str()].concat())
}

fn english(number: u32, ordinal: bool) -> Option<String> {
    let words = english_words(number)?;
    let words = if ordinal {
        ordinal_words(&words)
    } else {
        words
    };
    let mut characters = words.chars();
    let first = characters.next()?;
    Some(first.to_uppercase().chain(characters).collect())
}

fn english_words(number: u32) -> Option<String> {
    if number == 0 {
        return None;
    }
    let mut parts = Vec::new();
    for (scale, name) in [
        (1_000_000_000, "billion"),
        (1_000_000, "million"),
        (1_000, "thousand"),
    ] {
        let count = number.checked_div(scale)?.checked_rem(1000)?;
        if count > 0 {
            parts.push(format!("{} {name}", below_thousand(count)?));
        }
    }
    let rest = number.checked_rem(1000)?;
    if rest > 0 {
        parts.push(below_thousand(rest)?);
    }
    Some(parts.join(" "))
}

fn below_thousand(number: u32) -> Option<String> {
    let hundreds = usize::try_from(number.checked_div(100)?).ok()?;
    let rest = usize::try_from(number.checked_rem(100)?).ok()?;
    let mut parts = Vec::new();
    if hundreds > 0 {
        parts.push(format!("{} hundred", ONES.get(hundreds)?));
    }
    if rest >= 20 {
        let tens = TENS.get(rest.checked_div(10)?)?;
        match ONES.get(rest.checked_rem(10)?)? {
            &"" => parts.push((*tens).to_string()),
            ones => parts.push(format!("{tens}-{ones}")),
        }
    } else if rest > 0 {
        parts.push((*ONES.get(rest)?).to_string());
    }
    Some(parts.join(" "))
}

fn ordinal_words(words: &str) -> String {
    let split = words
        .rfind([' ', '-'])
        .map_or(0, |position| position.saturating_add(1));
    let (head, last) = words.split_at(split);
    let last = match last {
        "one" => "first".to_string(),
        "two" => "second".to_string(),
        "three" => "third".to_string(),
        "five" => "fifth".to_string(),
        "eight" => "eighth".to_string(),
        "nine" => "ninth".to_string(),
        "twelve" => "twelfth".to_string(),
        other if other.ends_with('y') => format!("{}ieth", other.trim_end_matches('y')),
        other => format!("{other}th"),
    };
    format!("{head}{last}")
}

fn roman(number: u32) -> Option<String> {
    if !(1..=3999).contains(&number) {
        return None;
    }
    const TABLE: [(u32, &str); 13] = [
        (1000, "m"),
        (900, "cm"),
        (500, "d"),
        (400, "cd"),
        (100, "c"),
        (90, "xc"),
        (50, "l"),
        (40, "xl"),
        (10, "x"),
        (9, "ix"),
        (5, "v"),
        (4, "iv"),
        (1, "i"),
    ];
    let mut remaining = number;
    let mut text = String::new();
    for (value, symbol) in TABLE {
        while remaining >= value {
            text.push_str(symbol);
            remaining = remaining.saturating_sub(value);
        }
    }
    Some(text)
}

fn letters(number: u32) -> Option<String> {
    repeated("abcdefghijklmnopqrstuvwxyz", number)
}

fn ordinal_suffix(number: u32) -> &'static str {
    let tens = number.checked_rem(100).unwrap_or(0);
    if (11..=13).contains(&tens) {
        return "th";
    }
    match number.checked_rem(10).unwrap_or(0) {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    }
}
