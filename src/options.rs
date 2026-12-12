pub const MIB: usize = 1 << 20;

/// The numeric IDs and hash widths are part of the file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Profile {
    Standard = 1,
    Compact = 2,
    Max = 3,
}

impl Profile {
    pub fn from_id(id: u8) -> Option<Self> {
        match id {
            1 => Some(Self::Standard),
            2 => Some(Self::Compact),
            3 => Some(Self::Max),
            _ => None,
        }
    }

    pub fn line_bits(self) -> u32 {
        match self {
            Self::Standard => 18,
            Self::Compact => 16,
            Self::Max => 19,
        }
    }

    pub fn match_bits(self) -> u32 {
        self.line_bits() + 4
    }
}

#[derive(Clone, Copy)]
pub struct Options {
    pub profile: Profile,
    pub threads: usize,
    pub memory: usize,
    pub block_size: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            profile: Profile::Standard,
            threads: 1,
            memory: 512 * MIB,
            block_size: 64 * MIB,
        }
    }
}

fn size(value: &str) -> Option<usize> {
    let (number, scale) = match value.as_bytes().last()? {
        b'k' | b'K' => (&value[..value.len() - 1], 1024),
        b'm' | b'M' => (&value[..value.len() - 1], MIB),
        b'g' | b'G' => (&value[..value.len() - 1], 1024 * MIB),
        _ => (value, 1),
    };
    number
        .parse::<usize>()
        .ok()?
        .checked_mul(scale)
        .filter(|&v| v != 0)
}

impl Options {
    pub fn parse(args: &[String], compress: bool) -> Result<(Self, &str, &str), &'static str> {
        let mut options = Self::default();
        let mut block_size = None;
        let mut paths = Vec::with_capacity(2);
        let mut args = args.iter().map(String::as_str);
        let mut positional_only = false;
        while let Some(flag) = args.next() {
            if positional_only || !flag.starts_with('-') || flag == "-" {
                if paths.len() == 2 {
                    return Err("expected exactly two paths");
                }
                paths.push(flag);
                continue;
            }
            if flag == "--" {
                positional_only = true;
                continue;
            }
            let mut value = || args.next().ok_or("missing option value");
            match flag {
                "-t" => {
                    options.threads = value()?
                        .parse()
                        .ok()
                        .filter(|&n| n > 0)
                        .ok_or("expected -t N with N >= 1")?
                }
                "--memory" => {
                    options.memory =
                        size(value()?).ok_or("expected a memory budget such as 512M")?
                }
                "--profile" if compress => {
                    options.profile = match value()? {
                        "standard" => Profile::Standard,
                        "compact" => Profile::Compact,
                        "max" => Profile::Max,
                        _ => return Err("expected --profile compact, standard or max"),
                    }
                }
                "--block-size" if compress => {
                    block_size = Some(
                        size(value()?)
                            .filter(|&n| u32::try_from(n).is_ok())
                            .ok_or("block size must be between 1 byte and 4 GiB minus one byte")?,
                    )
                }
                "--block-size" | "--profile" => {
                    return Err("this option only applies to compression");
                }
                _ => return Err("unknown option"),
            }
        }
        // Compact should fit a 64 MiB budget even on a long stream.
        options.block_size = block_size.unwrap_or(match options.profile {
            Profile::Compact => 8 * MIB,
            Profile::Standard | Profile::Max => options.block_size,
        });
        match paths.as_slice() {
            [input, output] => Ok((options, input, output)),
            _ => Err("expected input and output paths"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_can_precede_follow_or_separate_paths() {
        for command in ["-t 4 in out", "in -t 4 out", "in out -t 4"] {
            let args: Vec<_> = command.split_whitespace().map(String::from).collect();
            let (options, input, output) = Options::parse(&args, false).unwrap();
            assert_eq!((options.threads, input, output), (4, "in", "out"));
        }
        let paths = ["--", "-input", "-output"].map(String::from);
        assert_eq!(Options::parse(&paths, true).unwrap().1, "-input");
        for command in [
            "in out -t",
            "in out -x",
            "in out extra",
            "in -t 0 out",
            "in out --profile max",
        ] {
            let args: Vec<_> = command.split_whitespace().map(String::from).collect();
            assert!(Options::parse(&args, false).is_err());
        }
    }

    #[test]
    fn sizes_are_nonzero_and_checked() {
        assert_eq!(size("16M"), Some(16 * MIB));
        assert_eq!(size("1k"), Some(1024));
        assert_eq!(size("0"), None);
        assert_eq!(size(&format!("{}G", usize::MAX)), None);
    }

    #[test]
    fn compact_default_and_explicit_block_size_are_order_independent() {
        for (flags, mib) in [
            ("--profile compact", 8),
            ("--block-size 4M --profile compact", 4),
            ("--profile max --block-size 16M", 16),
            ("-t 4", 64),
        ] {
            let args: Vec<_> = format!("{flags} input output")
                .split_whitespace()
                .map(String::from)
                .collect();
            let (options, _, _) = Options::parse(&args, true).unwrap();
            assert_eq!(options.block_size, mib * MIB);
        }
    }
}
