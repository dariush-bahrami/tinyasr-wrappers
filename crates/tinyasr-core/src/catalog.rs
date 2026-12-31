use crate::{CoreError, SILERO_VAD_ID};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Component, Path};

const EMBEDDED_CATALOG_JSON: &str = include_str!("../data/model_catalog.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AssetKind {
    Asr,
    Vad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageInfo {
    pub code: String,
    pub name: String,
    pub native_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelAsset {
    pub id: String,
    pub kind: AssetKind,
    pub filename: String,
    pub installed_filename: String,
    pub url: String,
    pub compressed_bytes: u64,
    pub sha256: String,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub languages: Vec<LanguageInfo>,
}

impl ModelAsset {
    /// Ensures filenames cannot escape the target models directory.
    pub fn safe_installed_filename(&self) -> Result<&str, CoreError> {
        validate_safe_basename(&self.installed_filename)?;
        Ok(&self.installed_filename)
    }

    pub fn safe_filename(&self) -> Result<&str, CoreError> {
        validate_safe_basename(&self.filename)?;
        Ok(&self.filename)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelCatalog {
    pub catalog_version: u32,
    pub source_repo: String,
    pub source_revision: String,
    pub runtime_commit: String,
    pub assets: Vec<ModelAsset>,
}

impl ModelCatalog {
    pub fn embedded() -> Result<Self, CoreError> {
        Self::from_json_str(EMBEDDED_CATALOG_JSON)
    }

    pub fn from_json_str(raw: &str) -> Result<Self, CoreError> {
        let catalog: Self =
            serde_json::from_str(raw).map_err(|e| CoreError::CatalogParse(e.to_string()))?;
        catalog.validate_schema()?;
        Ok(catalog)
    }

    pub fn validate_schema(&self) -> Result<(), CoreError> {
        if self.catalog_version != 1 {
            return Err(CoreError::CatalogParse(format!(
                "unsupported catalog_version: {}",
                self.catalog_version
            )));
        }
        let mut seen_ids = HashSet::new();
        let mut seen_installed = HashSet::new();
        for asset in &self.assets {
            if asset.id.trim().is_empty() {
                return Err(CoreError::CatalogParse("empty asset id".to_string()));
            }
            if !seen_ids.insert(asset.id.as_str()) {
                return Err(CoreError::CatalogParse(format!(
                    "duplicate asset id: {}",
                    asset.id
                )));
            }
            asset.safe_filename()?;
            let installed = asset.safe_installed_filename()?;
            if !seen_installed.insert(installed) {
                return Err(CoreError::CatalogParse(format!(
                    "duplicate installed_filename: {installed}"
                )));
            }
            if asset.sha256.len() != 64 || !asset.sha256.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(CoreError::CatalogParse(format!(
                    "invalid sha256 for asset {}",
                    asset.id
                )));
            }
            if !asset.url.starts_with("https://") && !asset.url.starts_with("http://") {
                return Err(CoreError::CatalogParse(format!(
                    "invalid URL scheme for asset {}",
                    asset.id
                )));
            }
            if asset.kind == AssetKind::Asr {
                if asset.languages.is_empty() {
                    return Err(CoreError::CatalogParse(format!(
                        "ASR asset {} has no languages",
                        asset.id
                    )));
                }
                let mut seen_codes = HashSet::new();
                for lang in &asset.languages {
                    if !is_single_code_shape(&lang.code) {
                        return Err(CoreError::CatalogParse(format!(
                            "invalid language code {:?} in {}",
                            lang.code, asset.id
                        )));
                    }
                    if !seen_codes.insert(lang.code.as_str()) {
                        return Err(CoreError::CatalogParse(format!(
                            "duplicate language code {} in {}",
                            lang.code, asset.id
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn get(&self, id: &str) -> Option<&ModelAsset> {
        self.assets.iter().find(|a| a.id == id)
    }

    pub fn vad_asset(&self) -> Result<&ModelAsset, CoreError> {
        self.get(SILERO_VAD_ID)
            .ok_or_else(|| CoreError::UnknownPack(SILERO_VAD_ID.to_string()))
    }

    /// Enforces the `tinyasr` API v10 contract: exactly one valid language/script code
    /// belonging to the specified ASR pack.
    pub fn validate_language_selection(&self, pack_id: &str, code: &str) -> Result<(), CoreError> {
        let asset = self
            .get(pack_id)
            .ok_or_else(|| CoreError::UnknownPack(pack_id.to_string()))?;
        if asset.kind != AssetKind::Asr {
            return Err(CoreError::NotAsrPack(pack_id.to_string()));
        }
        if !is_single_code_shape(code) || !asset.languages.iter().any(|l| l.code == code) {
            return Err(CoreError::InvalidLanguageCode {
                pack_id: pack_id.to_string(),
                code: code.to_string(),
            });
        }
        Ok(())
    }
}

fn is_single_code_shape(code: &str) -> bool {
    !code.is_empty()
        && code == code.trim()
        && !code.contains(',')
        && !code.chars().any(char::is_whitespace)
}

pub(crate) fn validate_safe_basename(name: &str) -> Result<(), CoreError> {
    if name.is_empty() || name.contains('/') || name.contains('\\') {
        return Err(CoreError::InvalidFilename(name.to_string()));
    }
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(CoreError::InvalidFilename(name.to_string())),
    }
}
