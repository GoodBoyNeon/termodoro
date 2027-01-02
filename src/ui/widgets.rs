pub type Glyph = [&'static str; 5];

pub const DIGITS: [Glyph; 10] = [
    ["█████", "█   █", "█   █", "█   █", "█████"], // 0
    ["    █", "    █", "    █", "    █", "    █"], // 1
    ["█████", "    █", "█████", "█    ", "█████"], // 2
    ["█████", "    █", "█████", "    █", "█████"], // 3
    ["█   █", "█   █", "█████", "    █", "    █"], // 4
    ["█████", "█    ", "█████", "    █", "█████"], // 5
    ["█████", "█    ", "█████", "█   █", "█████"], // 6
    ["█████", "    █", "    █", "    █", "    █"], // 7
    ["█████", "█   █", "█████", "█   █", "█████"], // 8
    ["█████", "█   █", "█████", "    █", "█████"], // 9
];

pub const BAR_LENGTH: u8 = 67;
pub const BAR_FILLED: &str = "━";
pub const BAR_EMPTY: &str = "─";

pub const COLON: Glyph = ["     ", "  █  ", "     ", "  █  ", "     "];

fn glyph(c: char) -> Option<&'static Glyph> {
    match c {
        ':' => Some(&COLON),
        _ => c.to_digit(10).map(|d| &DIGITS[d as usize]),
    }
}

pub fn glyph_format(s: &str) -> String {
    (0..5)
        .map(|row| {
            s.chars()
                .filter_map(glyph)
                .map(|g| g[row])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn progress_bar(remaining_secs: u64, total_secs: u64) -> (String, String) {
    // let remaining_percent = remaining_secs / total_secs;
    let empty = (remaining_secs * BAR_LENGTH as u64 / total_secs) as usize;

    // format!(
    // "{}{}",
    (
        BAR_FILLED.repeat(BAR_LENGTH as usize - empty),
        BAR_EMPTY.repeat(empty),
    )
    // )
}
