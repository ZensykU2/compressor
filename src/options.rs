pub const MIB: usize = 1 << 20;

#[derive(Clone, Copy)]
pub struct Options {
    pub threads: usize,
    pub block_size: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            threads: 1,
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
    pub fn parse(mut args: &[String], compress: bool) -> Result<(Self, &str, &str), &'static str> {
        let mut options = Self::default();
        while args.len() > 2 {
            let (flag, value) = (&args[0], &args[1]);
            match flag.as_str() {
                "-t" => {
                    options.threads = value
                        .parse()
                        .ok()
                        .filter(|&n| n > 0)
                        .ok_or("expected -t N with N >= 1")?
                }
                "--block-size" if compress => {
                    options.block_size = size(value)
                        .filter(|&n| u32::try_from(n).is_ok())
                        .ok_or("block size must be between 1 byte and 4 GiB minus one byte")?
                }
                _ => return Err("unknown option or extra argument"),
            }
            args = &args[2..];
        }
        match args {
            [input, output] => Ok((options, input, output)),
            _ => Err("expected input and output paths"),
        }
    }
}

#[test]
fn sizes_are_nonzero_and_checked() {
    assert_eq!(size("16M"), Some(16 * MIB));
    assert_eq!(size("1k"), Some(1024));
    assert_eq!(size("0"), None);
    assert_eq!(size(&format!("{}G", usize::MAX)), None);
}
