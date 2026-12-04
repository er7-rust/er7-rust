//! Rustdoc is read on docs.rs, where a path into this source tree is a dead
//! link. Specification links in `src/` therefore name the repository at this
//! release's tag, and their targets must exist here.

use std::path::Path;

#[test]
fn specification_links_in_rustdoc_resolve() {
    let prefix = format!(
        "https://github.com/er7-rust/er7-rust/blob/serde-er7-v{}/serde-er7/",
        env!("CARGO_PKG_VERSION")
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut links = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        let source = std::fs::read_to_string(&path).unwrap();
        for target in source.split("](").skip(1) {
            let target = target.split(')').next().unwrap_or_default();
            assert!(
                !target.starts_with("../"),
                "{}: relative link {target}",
                path.display()
            );
            if !target.contains("/spec/") {
                continue;
            }
            let file = target.strip_prefix(&prefix).unwrap_or_else(|| {
                panic!("{}: {target} does not start with {prefix}", path.display())
            });
            assert!(root.join(file).is_file(), "{}: no {file}", path.display());
            links += 1;
        }
    }
    assert!(links > 0, "no specification links found");
}
