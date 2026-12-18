use flate2::{write::GzEncoder, Compression};
use std::{env, fs, io::Write, path::Path};

fn pack(dir: &Path, zip: &mut impl Write) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for file in entries {
        if file.is_dir() {
            pack(&file, zip);
            continue;
        }
        let name = file
            .strip_prefix("airplay")
            .unwrap()
            .to_str()
            .unwrap()
            .replace('\\', "/");
        let bytes = fs::read(&file).unwrap();
        zip.write_all(&(name.len() as u16).to_le_bytes()).unwrap();
        zip.write_all(name.as_bytes()).unwrap();
        zip.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
        zip.write_all(&bytes).unwrap();
    }
}
fn main() {
    println!("cargo:rerun-if-changed=airplay");
    println!("cargo:rerun-if-changed=icons/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let dst = Path::new(&env::var_os("OUT_DIR").unwrap()).join("receiver.gz");
    let mut z = GzEncoder::new(fs::File::create(dst).unwrap(), Compression::fast());
    pack(Path::new("airplay"), &mut z);
    z.write_all(&0u16.to_le_bytes()).unwrap();
    z.finish().unwrap();
    tauri_build::build()
}
