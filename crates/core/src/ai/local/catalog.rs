//! The model list the app can download (APP-13): what ships, and in a debug
//! build a test list. Every file is pinned by size and checksum.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::storage::paths::plain_file_name;

/// One file the app will fetch, pinned so a changed file is refused.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedFile {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogModel {
    pub id: String,
    pub label: String,
    /// How much memory it needs, in the words the screen uses.
    pub memory_label: String,
    pub recommended: bool,
    pub file_name: String,
    pub file: PinnedFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogRunner {
    pub build: String,
    pub file: PinnedFile,
}

/// What this app version can download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Catalog {
    pub runner: Option<CatalogRunner>,
    pub models: Vec<CatalogModel>,
}

/// A build of llama.cpp for this platform. None where the app has no build.
fn shipped_runner() -> Option<CatalogRunner> {
    let (asset, bytes, sha256) = if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        (
            "llama-b12017-bin-ubuntu-vulkan-x64.tar.gz",
            35_665_113,
            "e940a901831c2e157b6329b8738f6edd6b036889c07e4e39d4fc818831220f61",
        )
    } else if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        (
            "llama-b12017-bin-win-vulkan-x64.zip",
            37_514_219,
            "e3d43788fed7b2e5983320975cb21d91fbc2579698a497f0f8cecbe9c029312b",
        )
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        // Metal on Apple Silicon, built in (CH-92).
        (
            "llama-b12017-bin-macos-arm64.tar.gz",
            16_508_951,
            "4cfa51501cc3c602b404f43682e713405b4b946847876c5081d0a3f93ff26914",
        )
    } else {
        return None;
    };
    Some(CatalogRunner {
        build: "b12017".into(),
        file: PinnedFile {
            url: format!("https://github.com/ggml-org/llama.cpp/releases/download/b12017/{asset}"),
            bytes,
            sha256: sha256.into(),
        },
    })
}

/// A 1.2 MB model llama.cpp keeps for its own tests. A debug build lists only
/// this when `FREEORBIT_TEST_MODEL` is set, so a real run of the download, the
/// checksum, and the runner does not fetch gigabytes. A release build ignores it.
fn test_models() -> Option<Vec<CatalogModel>> {
    if !cfg!(debug_assertions) || std::env::var_os("FREEORBIT_TEST_MODEL").is_none() {
        return None;
    }
    let name = "stories260K-f32.gguf";
    let rev = "479896ec924af6d40fd419ab8f4d1eb2101de00d";
    Some(vec![CatalogModel {
        id: "test-stories".into(),
        label: "Test model".into(),
        memory_label: "very little".into(),
        recommended: true,
        file_name: name.into(),
        file: PinnedFile {
            url: format!(
                "https://huggingface.co/ggml-org/test-model-stories260K/resolve/{rev}/{name}"
            ),
            bytes: 1_185_376,
            sha256: "270cba1bd5109f42d03350f60406024560464db173c0e387d91f0426d3bd256d".into(),
        },
    }])
}

/// The list for a data folder: the shipped one, or in a debug build a test
/// one, chosen here in this order. `FREEORBIT_TEST_CATALOG=test-catalog.json`
/// reads the whole list from that file in the folder, as a scenario wrote it,
/// so the stand-in serves the model and the runner. `FREEORBIT_TEST_MODEL`
/// lists only the 1.2 MB test model. A release build always ships its own.
pub fn catalog_for(data_dir: &Path) -> Catalog {
    if let Some(catalog) = test_catalog_file(data_dir) {
        return catalog;
    }
    let shipped = shipped_catalog();
    match test_models() {
        Some(models) => Catalog { models, ..shipped },
        None => shipped,
    }
}

fn test_catalog_file(data_dir: &Path) -> Option<Catalog> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let name = std::env::var("FREEORBIT_TEST_CATALOG").ok()?;
    if !plain_file_name(&name) {
        return None;
    }
    catalog_from_json(&fs::read_to_string(data_dir.join(name)).ok()?)
}

/// A catalog written as JSON, in the shape of `Catalog`. Refused when an id,
/// a file name, or the runner's build is not a plain name, since each becomes
/// a path under the models folder (SEC-060).
pub fn catalog_from_json(text: &str) -> Option<Catalog> {
    let catalog: Catalog = serde_json::from_str(text).ok()?;
    let runner_plain = catalog
        .runner
        .as_ref()
        .is_none_or(|runner| plain_file_name(&runner.build));
    let models_plain = catalog
        .models
        .iter()
        .all(|model| plain_file_name(&model.id) && plain_file_name(&model.file_name));
    (runner_plain && models_plain).then_some(catalog)
}

/// The list this app ships. Each address names a fixed revision of the file.
pub fn shipped_catalog() -> Catalog {
    let model = |id: &str,
                 label: &str,
                 memory: &str,
                 recommended,
                 repo: &str,
                 rev: &str,
                 name: &str,
                 bytes,
                 sha: &str| {
        CatalogModel {
            id: id.into(),
            label: label.into(),
            memory_label: memory.into(),
            recommended,
            file_name: name.into(),
            file: PinnedFile {
                url: format!("https://huggingface.co/google/{repo}/resolve/{rev}/{name}"),
                bytes,
                sha256: sha.into(),
            },
        }
    };
    Catalog {
        runner: shipped_runner(),
        models: {
            vec![
                model(
                    "gemma-4-e4b",
                    "Gemma 4 E4B",
                    "about 8 GB",
                    true,
                    "gemma-4-E4B-it-qat-q4_0-gguf",
                    "4b4a2c1d584be7264f87aac328a1bc739ce81b6c",
                    "gemma-4-E4B_q4_0-it.gguf",
                    5_154_941_280,
                    "676c35070db6dbe52f93e9c864ee0fba4eddea94b9c875d9cb10daff453fbaee",
                ),
                model(
                    "gemma-4-26b",
                    "Gemma 4 26B",
                    "about 18 GB",
                    false,
                    "gemma-4-26B-A4B-it-qat-q4_0-gguf",
                    "d1c082be9cf3c8a514acf63b8761f4b41935842e",
                    "gemma-4-26B_q4_0-it.gguf",
                    14_439_363_584,
                    "3eca3b8f6d7baf218a7dd6bba5fb59a56ee25fe2d567b6f5f589b4f697eca51d",
                ),
            ]
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_catalog_written_as_json_reads_back_and_a_broken_one_is_refused() {
        let text = r#"{"runner":{"build":"stand-in","file":{"url":"http://127.0.0.1:11435/models/runner.tar.gz","bytes":10,"sha256":"ab"}},
            "models":[{"id":"m","label":"M","memory_label":"little","recommended":true,"file_name":"m.gguf",
            "file":{"url":"http://127.0.0.1:11435/models/m.gguf","bytes":5,"sha256":"cd"}}]}"#;
        let catalog = catalog_from_json(text).unwrap();
        assert_eq!(catalog.runner.unwrap().build, "stand-in");
        assert_eq!(catalog.models[0].file.bytes, 5);
        assert!(catalog_from_json(r#"{"models":[{"id":"m"}]}"#).is_none());
    }

    #[test]
    fn a_catalog_whose_names_would_leave_the_models_folder_is_refused() {
        let with = |id: &str, file: &str, build: &str| {
            format!(
                r#"{{"runner":{{"build":"{build}","file":{{"url":"u","bytes":1,"sha256":"s"}}}},"models":[{{"id":"{id}","label":"M","memory_label":"m","recommended":true,"file_name":"{file}","file":{{"url":"u","bytes":1,"sha256":"s"}}}}]}}"#
            )
        };
        assert!(catalog_from_json(&with("m", "m.gguf", "b")).is_some());
        assert!(catalog_from_json(&with("..", "m.gguf", "b")).is_none());
        assert!(catalog_from_json(&with("m", "../m.gguf", "b")).is_none());
        assert!(catalog_from_json(&with("m", "m.gguf", "a/b")).is_none());
    }
}
