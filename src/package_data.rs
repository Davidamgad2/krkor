use std::{env, io, path::PathBuf};
use windows_sys::Win32::{
    Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_SUCCESS},
    Storage::Packaging::Appx::GetCurrentPackageFamilyName,
};

// MSIX installs to a read-only, version-specific directory. Use the package's
// per-user LocalState directory so updates keep media and pairing state.
pub(crate) fn local_state() -> io::Result<Option<PathBuf>> {
    let mut name = [0u16; 128];
    let mut length = name.len() as u32;
    // SAFETY: length is the capacity in UTF-16 code units, including the NUL.
    match unsafe { GetCurrentPackageFamilyName(&mut length, name.as_mut_ptr()) } {
        APPMODEL_ERROR_NO_PACKAGE => Ok(None),
        ERROR_SUCCESS => {
            let family = String::from_utf16(&name[..length as usize - 1])
                .map_err(|_| io::Error::other("Invalid package family."))?;
            let base = env::var_os("LOCALAPPDATA")
                .ok_or_else(|| io::Error::other("Missing LOCALAPPDATA."))?;
            Ok(Some(
                PathBuf::from(base)
                    .join("Packages")
                    .join(family)
                    .join("LocalState"),
            ))
        }
        error => Err(io::Error::from_raw_os_error(error as i32)),
    }
}
