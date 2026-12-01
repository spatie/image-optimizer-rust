//! Compile the Markdown examples into native-tool integration tests.

use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn collect_pages(directory: &Path, pages: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_pages(&path, pages)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=README.md");
    println!("cargo:rerun-if-changed=docs");

    let mut pages = vec![PathBuf::from("README.md")];
    collect_pages(Path::new("docs"), &mut pages)?;
    pages.sort();

    let mut tests = String::new();
    let mut guides = String::new();
    for (index, path) in pages.iter().enumerate() {
        let name = format!("page_{index}");
        if path.starts_with("docs") {
            let absolute = fs::canonicalize(path)?;
            let absolute = absolute.to_str().ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Documentation paths must be UTF-8",
                )
            })?;
            guides.push_str(&format!(
                "#[doc = include_str!({absolute:?})]\nmod {name} {{}}\n"
            ));
        }
        let text = fs::read_to_string(path)?;
        let mut fence = None;
        let mut code = String::new();
        let mut number = 0;
        for line in text.lines() {
            if let Some(language) = line.strip_prefix("```") {
                if let Some(rust) = fence.take() {
                    if rust {
                        number += 1;
                        tests.push_str(&format!(
                            "documentation_example!({name}_{number}, {{\n{code}}});\n"
                        ));
                    }
                    code.clear();
                } else {
                    fence = Some(language.split(',').next() == Some("rust"));
                }
            } else if fence == Some(true) {
                let line = if line == "#" {
                    ""
                } else if let Some(hidden) = line.strip_prefix("# ") {
                    hidden
                } else if line.starts_with("##") {
                    &line[1..]
                } else {
                    line
                };
                code.push_str(line);
                code.push('\n');
            }
        }
        assert!(fence.is_none(), "Unclosed code fence in {}", path.display());
    }
    assert!(!tests.is_empty(), "No Rust documentation examples found");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(output.join("guides.rs"), guides)?;
    fs::write(output.join("documentation.rs"), tests)
}
