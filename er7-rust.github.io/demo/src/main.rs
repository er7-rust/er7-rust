//! The paths page supplies a path on stdin. Only the fixed sample is parsed.
#![forbid(unsafe_code)]

use std::io::{self, Read};

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().take(97).read_to_string(&mut input)?;
    if input.len() > 96 {
        return Ok(());
    }
    let Ok(path) = er7_core::Path::parse(&input) else {
        return Ok(());
    };
    let message = er7_core::parse(include_str!("../sample.er7")).expect("valid demo fixture");

    // Empty output means an invalid path. The fixed fixture has no NULs,
    // including in decoded values. Empty strings remain distinct from no rows.
    print!("{path}");
    let raw = message.query_path_raw(&path);
    let decoded = message.query_path(&path);
    for (wire, text) in raw.iter().zip(decoded) {
        print!("\0{wire}\0{text}");
    }
    Ok(())
}
