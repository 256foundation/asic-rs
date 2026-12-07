use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

use super::FirmwareImage;

const CHECKSUM_SIZE: usize = 32;
const HEADER_SIZE: usize = CHECKSUM_SIZE + 4;
const MAX_FILENAME_BYTES: usize = 4096;

#[derive(Clone)]
pub(super) struct DiskCache {
    root: PathBuf,
    max_bytes: u64,
}

impl DiskCache {
    pub(super) fn new(directory: &Path, max_bytes: u64) -> Result<Self> {
        ensure!(
            !directory.as_os_str().is_empty(),
            "Firmware cache directory is empty"
        );
        let root = directory.join("asic-rs-firmware-v1");
        fs::create_dir_all(&root)
            .with_context(|| format!("Could not create firmware cache at {}", root.display()))?;
        let cache = Self {
            root: root.canonicalize()?,
            max_bytes,
        };
        let _lock = cache.lock()?;
        remove_pending(&cache.root.join(".pending"))?;
        cache.prune(max_bytes, None)?;
        Ok(cache)
    }

    fn lock(&self) -> Result<File> {
        let path = self.root.join(".lock");
        let file = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("Could not open firmware cache lock at {}", path.display()))?;
        file.lock().context("Could not lock firmware cache")?;
        Ok(file)
    }

    pub(super) async fn load(&self, key: &str) -> Result<Option<FirmwareImage>> {
        let cache = self.clone();
        let key = Sha256::digest(key.as_bytes());
        tokio::task::spawn_blocking(move || {
            let _lock = cache.lock()?;
            let path = cache.root.join(format!("{key:x}.image"));
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
                Err(error) => return Err(error.into()),
            };
            if !metadata.is_file() || metadata.len() > cache.max_bytes {
                return Ok(None);
            }
            let mut file = File::open(&path)?;
            match read_image(&mut file, &key, metadata.len()) {
                Ok(image) => {
                    file.set_modified(SystemTime::now())?;
                    Ok(Some(image))
                }
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::InvalidData | io::ErrorKind::UnexpectedEof
                    ) =>
                {
                    drop(file);
                    fs::remove_file(path)?;
                    Ok(None)
                }
                Err(error) => Err(error.into()),
            }
        })
        .await?
    }

    pub(super) async fn store(&self, key: &str, image: FirmwareImage) -> Result<FirmwareImage> {
        if image.filename.len() > MAX_FILENAME_BYTES {
            return Ok(image);
        }
        let size = HEADER_SIZE as u64 + image.filename.len() as u64 + image.bytes.len() as u64;
        if size > self.max_bytes {
            return Ok(image);
        }
        let cache = self.clone();
        let key = Sha256::digest(key.as_bytes());
        tokio::task::spawn_blocking(move || {
            let _lock = cache.lock()?;
            let path = cache.root.join(format!("{key:x}.image"));
            // The directory lock also protects this temporary filename from
            // other processes; opening it anew discards an interrupted write.
            let pending = cache.root.join(".pending");
            remove_pending(&pending)?;
            let result = (|| -> Result<()> {
                let mut file = File::options()
                    .write(true)
                    .create_new(true)
                    .open(&pending)?;
                let name_size = u32::try_from(image.filename.len())?.to_le_bytes();
                let checksum = checksum(&key, &name_size, image.filename.as_bytes(), &image.bytes);
                file.write_all(&checksum)?;
                file.write_all(&name_size)?;
                file.write_all(image.filename.as_bytes())?;
                file.write_all(&image.bytes)?;
                file.sync_all()?;
                drop(file);
                cache.prune(cache.max_bytes - size, Some(&path))?;
                fs::rename(&pending, &path)?;
                Ok(())
            })();
            if result.is_err() {
                let _ = fs::remove_file(pending);
            }
            result?;
            Ok(image)
        })
        .await?
    }

    fn prune(&self, mut remaining: u64, replacing: Option<&Path>) -> Result<()> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();
            if Some(path.as_path()) == replacing || !entry.file_type()?.is_file() {
                continue;
            }
            let owned = path
                .extension()
                .is_some_and(|extension| extension == "image")
                && path
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
                    });
            if owned {
                let metadata = entry.metadata()?;
                entries.push((metadata.modified()?, metadata.len(), path));
            }
        }
        entries.sort_unstable_by(|left, right| {
            right.0.cmp(&left.0).then_with(|| left.2.cmp(&right.2))
        });
        for (_, size, path) in entries {
            if size <= remaining {
                remaining -= size;
            } else {
                fs::remove_file(path)?;
            }
        }
        Ok(())
    }
}

fn remove_pending(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn checksum(key: &[u8], name_size: &[u8; 4], name: &[u8], bytes: &[u8]) -> [u8; CHECKSUM_SIZE] {
    let mut hash = Sha256::new();
    hash.update(key);
    hash.update(name_size);
    hash.update(name);
    hash.update(bytes);
    hash.finalize().into()
}

fn read_image(file: &mut File, key: &[u8], size: u64) -> io::Result<FirmwareImage> {
    let mut digest = [0; CHECKSUM_SIZE];
    let mut name_size = [0; 4];
    file.read_exact(&mut digest)?;
    file.read_exact(&mut name_size)?;
    let name_len = u32::from_le_bytes(name_size) as usize;
    if name_len > MAX_FILENAME_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid cached firmware filename size",
        ));
    }
    let mut filename = vec![0; name_len];
    file.read_exact(&mut filename)?;
    let mut bytes = Vec::new();
    let payload_size = size.saturating_sub((HEADER_SIZE + name_len) as u64);
    file.take(payload_size.saturating_add(1))
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != payload_size || checksum(key, &name_size, &filename, &bytes) != digest
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Cached firmware checksum mismatch",
        ));
    }
    let filename = String::from_utf8(filename)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    Ok(FirmwareImage::new(filename, bytes))
}
