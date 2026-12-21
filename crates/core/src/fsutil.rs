//! Small file helpers shared by modules that write Naurix-owned files: an atomic replace, a content
//! hash and a tree walk that refuses symbolic links. Portable; OS differences stay in `platform`.

use crate::persistence::new_id;
use sha2::{Digest, Sha256};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// Replace `path` with `bytes` atomically: write a temporary file in the same folder, then rename it
/// over the target. With `like`, the temporary file first takes that file's permissions.
pub fn write_atomic(path: &Path, bytes: &[u8], like: Option<&Path>) -> io::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no parent folder"))?;
    std::fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(".naurix-tmp-{}", new_id()));
    let res = (|| {
        std::fs::write(&tmp, bytes)?;
        if let Some(src) = like {
            if let Ok(m) = std::fs::metadata(src) {
                let _ = std::fs::set_permissions(&tmp, m.permissions());
            }
        }
        std::fs::rename(&tmp, path)
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    res
}

/// Lowercase hex SHA-256 of a file's contents, read in chunks.
pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

/// One entry below a walked root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Path relative to the root.
    pub rel: PathBuf,
    pub is_dir: bool,
    /// Size in bytes (0 for folders).
    pub len: u64,
}

/// Every folder and file below `root` (not `root` itself), parents before children. A symbolic link
/// anywhere in the tree is an error (`InvalidInput`): links are never followed or copied.
pub fn walk(root: &Path) -> io::Result<Vec<Entry>> {
    let mut out = Vec::new();
    let mut stack = vec![PathBuf::new()];
    while let Some(rel) = stack.pop() {
        let mut children: Vec<_> = std::fs::read_dir(root.join(&rel))?.collect::<Result<_, _>>()?;
        children.sort_by_key(|e| e.file_name());
        for c in children {
            let md = std::fs::symlink_metadata(c.path())?;
            let child = rel.join(c.file_name());
            if md.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("symbolic link at {}", child.display()),
                ));
            }
            if md.is_dir() {
                out.push(Entry {
                    rel: child.clone(),
                    is_dir: true,
                    len: 0,
                });
                stack.push(child);
            } else {
                out.push(Entry {
                    rel: child,
                    is_dir: false,
                    len: md.len(),
                });
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("naurix-fsutil-{tag}-{}", new_id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn atomic_write_replaces_and_leaves_no_temporary_file() {
        let d = tmpdir("atomic");
        let f = d.join("a.json");
        write_atomic(&f, b"one", None).unwrap();
        write_atomic(&f, b"two", Some(&f)).unwrap();
        assert_eq!(std::fs::read(&f).unwrap(), b"two");
        let names: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, vec![std::ffi::OsString::from("a.json")]);
    }

    #[test]
    fn hash_matches_known_value() {
        let d = tmpdir("hash");
        std::fs::write(d.join("x"), b"abc").unwrap();
        assert_eq!(
            sha256_file(&d.join("x")).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn walk_lists_nested_entries_parents_first() {
        let d = tmpdir("walk");
        std::fs::create_dir_all(d.join("a/b")).unwrap();
        std::fs::write(d.join("a/b/f.md"), b"hello").unwrap();
        std::fs::write(d.join("top"), b"").unwrap();
        let e = walk(&d).unwrap();
        let pos = |p: &str| e.iter().position(|x| x.rel == Path::new(p)).unwrap();
        assert!(pos("a") < pos("a/b") && pos("a/b") < pos("a/b/f.md"));
        assert_eq!(e[pos("a/b/f.md")].len, 5);
        assert!(!e[pos("top")].is_dir);
        assert_eq!(e.len(), 4);
    }

    #[cfg(unix)]
    #[test]
    fn walk_refuses_a_symbolic_link() {
        let d = tmpdir("link");
        std::fs::create_dir_all(d.join("a")).unwrap();
        crate::platform::symlink_dir(&d, &d.join("a/l")).unwrap();
        assert_eq!(walk(&d).unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }
}
