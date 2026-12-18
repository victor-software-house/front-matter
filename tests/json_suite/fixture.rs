use std::fs;
use std::path::Path;

pub(crate) fn cases(prefix: &str) -> Vec<(String, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/json-suite");
    let mut cases: Vec<(String, String)> = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("the suite folder does not open: {error}"))
        .map(|entry| entry.unwrap_or_else(|error| panic!("an entry does not read: {error}")))
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(prefix).then(|| {
                let text = fs::read_to_string(entry.path())
                    .unwrap_or_else(|error| panic!("{name} is not UTF-8 text: {error}"));
                (name, text)
            })
        })
        .collect();
    cases.sort();
    assert!(!cases.is_empty(), "no case starts with {prefix}");
    cases
}
