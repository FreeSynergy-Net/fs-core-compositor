//! Graph row: the crate depends on `fs-core-code`, `fs-core-value`, the entry contract, the sources port, the ONE list of characters (`fs-core-characters`), the ONE engine contract, the ONE key table of the door and the TOML
//! parser only (no engine crate, no toolkit, only the engine-free component crate, no Blinc, no runtime, no rpc); its tests use the two kits and nothing else. Read from the manifest, so a new dependency line shows up at once.
//!
//! Pattern: Example-based manifest scan; mutant: add `fs-rpc` to `[dependencies]` -> red.
//!
//! Written with AI help (Claude Sonnet 5.5).

const ALLOWED: [&str; 11] = [
    "fs-core-characters",
    "fs-core-compositor-component",
    "fs-object-grid-layout",
    "fs-door-keys",
    "fs-object-shortcut",
    "fs-core-code",
    "fs-core-value",
    "fs-core-compositor-contract",
    "fs-core-compositor-sources",
    "fs-core-engine",
    "toml",
];
/// Tests may use the fakes of the kits and nothing else (the engine kit is a dev-dependency only).
const ALLOWED_DEV: [&str; 2] = ["fs-core-compositor-kit", "fs-core-engine-kit"];

fn dependency_names(manifest: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines() {
        if line.starts_with('[') {
            inside = line.trim() == format!("[{section}]");
        } else if inside && !line.trim_start().starts_with('#') {
            names.extend(line.split_once('=').map(|(name, _)| name.trim().to_owned()));
        }
    }
    names.retain(|name| !name.is_empty());
    names
}

fn forbidden(manifest: &str) -> Vec<String> {
    let normal = dependency_names(manifest, "dependencies")
        .into_iter()
        .filter(|n| !ALLOWED.contains(&n.as_str()));
    let dev = dependency_names(manifest, "dev-dependencies")
        .into_iter()
        .filter(|n| !ALLOWED_DEV.contains(&n.as_str()));
    let build = dependency_names(manifest, "build-dependencies");
    normal.chain(dev).chain(build).collect()
}

#[test]
fn the_crate_has_only_its_allowed_dependencies() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    assert_eq!(forbidden(&manifest), Vec::<String>::new());
}

#[test]
fn mutant_an_extra_dependency_is_found() {
    let manifest = "[dependencies]\nfs-core-value = \"1\"\nfs-rpc = \"1\"\n[dev-dependencies]\nfs-core-compositor-kit = \"1\"\ntokio = \"1\"\n[build-dependencies]\ncc = \"1\"\n";
    assert_eq!(forbidden(manifest), ["fs-rpc", "tokio", "cc"]);
}

#[test]
fn mutant_the_engine_kit_in_the_normal_dependencies_is_found() {
    let manifest = "[dependencies]\nfs-core-engine-kit = \"1\"\n";
    assert_eq!(forbidden(manifest), ["fs-core-engine-kit"]);
}

#[test]
fn mutant_an_engine_crate_or_a_runtime_in_the_normal_dependencies_is_found() {
    let manifest = "[dependencies]\nfs-engine-blinc = \"1\"\nfs-core-compositor-kit = \"1\"\nfs-core-engine-kit = \"1\"\ntokio = \"1\"\n";
    assert_eq!(
        forbidden(manifest),
        [
            "fs-engine-blinc",
            "fs-core-compositor-kit",
            "fs-core-engine-kit",
            "tokio"
        ]
    );
}
