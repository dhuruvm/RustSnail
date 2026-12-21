use anyhow::{Result, bail};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct LocalStorage {
    root: PathBuf,
}

impl LocalStorage {
    pub fn new(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref().to_path_buf();
        std::fs::create_dir_all(&root)?;
        Ok(Self { root })
    }

    fn safe_path(&self, key: &str) -> Result<PathBuf> {
        if key.is_empty()
            || key.contains('\\')
            || key.contains('/')
            || key.split('.').any(|part| part.is_empty() || part == "..")
        {
            bail!("storage keys must be flat names");
        }
        Ok(self.root.join(key))
    }

    pub fn put(&self, key: &str, bytes: &[u8]) -> Result<()> {
        std::fs::write(self.safe_path(key)?, bytes)?;
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<Vec<u8>> {
        Ok(std::fs::read(self.safe_path(key)?)?)
    }

    pub fn delete(&self, key: &str) -> Result<()> {
        std::fs::remove_file(self.safe_path(key)?)?;
        Ok(())
    }
}
