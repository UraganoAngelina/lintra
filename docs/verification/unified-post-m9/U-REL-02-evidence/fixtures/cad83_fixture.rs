//! U-REL-02: writes the public synthetic CAD83 T1 files of unit 501 (the
//! submission `501-T1` of the desktop CAD e2e test) as `<trace>.dat`, one
//! record per line, with the same builder as the tests.
#[allow(dead_code)]
mod cad83 {
    include!(concat!(env!("LINTRA_REPO"), "/tests/support/cad83_records.rs"));
}
fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).expect("output dir"));
    std::fs::create_dir_all(&out).unwrap();
    for (trace, records) in cad83::rows("501", 1) {
        let mut bytes = Vec::new();
        for record in records {
            bytes.extend(record);
            bytes.push(b'\n');
        }
        std::fs::write(out.join(format!("{trace}.dat")), bytes).unwrap();
    }
}
