use core::fmt;

#[derive(clap::ValueEnum, Default, Clone, Copy)]
pub enum GobanSize {
    #[value(name = "9")]
    Goban9,
    #[value(name = "13")]
    Goban13,
    #[default]
    #[value(name = "15")]
    Goban15,
    #[value(name = "19")]
    Goban19,
}

impl GobanSize {
    pub fn size(&self) -> usize {
        match self {
            GobanSize::Goban9 => 9,
            GobanSize::Goban13 => 13,
            GobanSize::Goban15 => 15,
            GobanSize::Goban19 => 19,
        }
    }
}

impl fmt::Display for GobanSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GobanSize::Goban9 => write!(f, "9"),
            GobanSize::Goban13 => write!(f, "13"),
            GobanSize::Goban15 => write!(f, "15"),
            GobanSize::Goban19 => write!(f, "19"),
        }
    }
}

#[derive(clap::Parser)]
pub struct Args {
    #[arg(short = 's', long = "size", default_value_t)]
    pub goban_size: GobanSize,
}
