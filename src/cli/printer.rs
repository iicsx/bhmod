pub enum Color {
    Red,
    Green,
    Yellow,
    Blue,
    Reset,
}

impl Color {
    fn as_ansi(&self) -> &'static str {
        match self {
            Color::Red => "\x1b[0;31m",
            Color::Green => "\x1b[0;32m",
            Color::Yellow => "\x1b[1;33m",
            Color::Blue => "\x1b[0;34m",
            Color::Reset => "\x1b[0m",
        }
    }
}

pub fn print_color(color: Color, message: &str) {
    println!("{}{}{}", color.as_ansi(), message, Color::Reset.as_ansi());
}

pub fn print_error(message: &str) {
    println!(
        "{}Error: {}{}",
        Color::Red.as_ansi(),
        message,
        Color::Reset.as_ansi()
    )
}

pub fn print_warning(message: &str) {
    println!(
        "{}Warning: {}{}",
        Color::Yellow.as_ansi(),
        message,
        Color::Reset.as_ansi()
    )
}

pub fn print_success(message: &str) {
    println!(
        "{}{}{}",
        Color::Green.as_ansi(),
        message,
        Color::Reset.as_ansi()
    )
}

#[allow(dead_code)]
pub fn print_info(message: &str) {
    println!(
        "{}{}{}",
        Color::Blue.as_ansi(),
        message,
        Color::Reset.as_ansi()
    )
}
