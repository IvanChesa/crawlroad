//! The Recycle Bin. All that is known of it is here, so that what does the
//! work can be changed for another without touching anything else.
//!
//! `trash` is not maintained any more. It does what is needed, which is to fail
//! when there is no Recycle Bin and not to delete, and that is tested here.

use std::path::Path;

use anyhow::{Result, anyhow, bail};

/// Put a file or a folder in the Recycle Bin of the system. If there is none
/// for that disk, or it does not fit, it stays where it was.
pub fn recycle(path: &Path) -> Result<()> {
    #[allow(unused_mut)]
    let mut bin = trash::TrashContext::new();
    #[cfg(target_os = "macos")]
    {
        use trash::macos::{DeleteMethod, TrashContextExtMacos};
        // The other way asks the Finder, and the person for permission.
        bin.set_delete_method(DeleteMethod::NsFileManager);
    }
    bin.delete(path).map_err(|error| match error {
        trash::Error::Os { description, .. } | trash::Error::Unknown { description } => {
            anyhow!(description)
        }
        other => anyhow!(other.to_string()),
    })?;
    if path.symlink_metadata().is_ok() {
        bail!("the system said that it was done, but it is still there");
    }
    Ok(())
}
