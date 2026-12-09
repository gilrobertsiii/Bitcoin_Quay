use std::fs;
use std::path::Path;

/// Write bytes and restrict the path to owner read/write on Unix hosts.
pub fn write_secret_file(
    path: impl AsRef<Path>,
    contents: impl AsRef<[u8]>,
) -> std::io::Result<()> {
    fs::write(path.as_ref(), contents.as_ref())?;
    restrict_secret_path(path)
}

pub fn restrict_secret_path(path: impl AsRef<Path>) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}
