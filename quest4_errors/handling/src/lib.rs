use std::fs::OpenOptions;
use std::io::ErrorKind;
use std::path::Path;

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    let mut file = match OpenOptions::new().append(true).open(path) {
        Ok(file) => file,

        Err(error) if error.kind() == ErrorKind::NotFound => {
            OpenOptions::new().append(true).create(true).open(path).unwrap()
        }

        Err(error) => panic!("{}", error),
    };

    use std::io::Write;
    file.write_all(content.as_bytes()).unwrap();
}