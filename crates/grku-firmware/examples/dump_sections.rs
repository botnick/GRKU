// Scratch: decode an update file and write each section of the payload to OUT/<name>.bin.
use std::{env, fs};
fn main() -> anyhow::Result<()> {
    let a: Vec<String> = env::args().collect();
    let file = fs::read(&a[1])?;
    let up = grku_firmware::update::Update::read(&file)?;
    let d = &up.decoded;
    fs::create_dir_all(&a[2])?;
    let mut pos = 0;
    while pos + 16 <= d.len() {
        let tag = &d[pos..pos + 8];
        let name: String = tag.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
        let size = u32::from_le_bytes(d[pos + 12..pos + 16].try_into()?) as usize;
        let body = &d[pos + 16..(pos + 16 + size).min(d.len())];
        println!("{name} {size}");
        fs::write(format!("{}/{}.bin", a[2], name.replace('/', "_")), body)?;
        if name == "RES" { break; }
        pos += 16 + size;
    }
    Ok(())
}
