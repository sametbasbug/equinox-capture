use std::{io, path::Path};

pub const DEFAULT_PREFIX: &str = "Screenshot";

pub fn valid_prefix(prefix: &str) -> bool {
    !prefix.is_empty()
        && prefix.len() <= 180
        && prefix != "."
        && prefix != ".."
        && !prefix.chars().any(|ch| ch.is_control() || "<>:\"/\\|?*".contains(ch))
}

pub fn next_number(directory: &Path, prefix: &str, start: u32) -> io::Result<u32> {
    for number in start..=u32::MAX {
        let mut occupied = false;
        // Keep the sequence shared when the user switches between PNG and JPEG.
        for extension in ["png", "jpg", "jpeg"] {
            match directory.join(format!("{prefix}_{number}.{extension}")).symlink_metadata() {
                Ok(_) => { occupied = true; break; }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        if !occupied { return Ok(number); }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "no free screenshot number"))
}
