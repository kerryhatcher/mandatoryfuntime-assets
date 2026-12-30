use anyhow::Context;
use glutin::error::ErrorKind;
use std::{env, os::unix::process::CommandExt, path::Path, process::Command};
use three_d::WindowError;

const RETRIED: &str = "MFT_PREVIEW_SOFTWARE_RETRY";

fn retry_command(
    error: &WindowError,
    retried: bool,
    manifests: &[&Path],
) -> anyhow::Result<Option<Command>> {
    if retried
        || !matches!(error, WindowError::GlutinError(e) if e.error_kind() == ErrorKind::OutOfMemory)
    {
        return Ok(None);
    }
    let Some(mesa) = manifests.iter().find(|path| path.is_file()) else {
        return Ok(None);
    };

    // GLVND has already selected a driver. A fresh process must select Mesa
    // before it loads EGL, since NVIDIA ignores LIBGL_ALWAYS_SOFTWARE.
    let mut command = Command::new(env::current_exe()?);
    command
        .args(env::args_os().skip(1))
        .env(RETRIED, "1")
        .env("LIBGL_ALWAYS_SOFTWARE", "1")
        .env("__EGL_VENDOR_LIBRARY_FILENAMES", mesa)
        .env("__GLX_VENDOR_LIBRARY_NAME", "mesa");
    Ok(Some(command))
}

pub(super) fn retry_on_oom(error: &WindowError) -> anyhow::Result<()> {
    let manifests = [
        Path::new("/etc/glvnd/egl_vendor.d/50_mesa.json"),
        Path::new("/usr/share/glvnd/egl_vendor.d/50_mesa.json"),
    ];
    if let Some(mut command) = retry_command(error, env::var_os(RETRIED).is_some(), &manifests)? {
        log::warn!("Graphics memory exhausted. Retrying preview with Mesa software rendering.");
        return Err(command.exec()).context("Could not restart the preview with Mesa");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::HashMap, ffi::OsStr};

    #[test]
    fn allocation_failure_retries_same_preview_once_with_mesa() -> anyhow::Result<()> {
        let manifest = tempfile::NamedTempFile::new()?;
        let paths = [manifest.path()];
        let oom = WindowError::GlutinError(ErrorKind::OutOfMemory.into());
        let command = retry_command(&oom, false, &paths)?.unwrap();
        assert_eq!(command.get_program(), env::current_exe()?);
        assert!(command.get_args().eq(env::args_os().skip(1)));
        let vars: HashMap<_, _> = command.get_envs().collect();
        assert_eq!(vars[OsStr::new(RETRIED)], Some(OsStr::new("1")));
        assert_eq!(
            vars[OsStr::new("LIBGL_ALWAYS_SOFTWARE")],
            Some(OsStr::new("1"))
        );
        assert_eq!(
            vars[OsStr::new("__EGL_VENDOR_LIBRARY_FILENAMES")],
            Some(manifest.path().as_os_str())
        );
        assert_eq!(
            vars[OsStr::new("__GLX_VENDOR_LIBRARY_NAME")],
            Some(OsStr::new("mesa"))
        );
        assert!(retry_command(&oom, true, &paths)?.is_none());
        Ok(())
    }

    #[test]
    fn preserve_errors_without_mesa_or_for_other_failures() -> anyhow::Result<()> {
        let manifest = tempfile::NamedTempFile::new()?;
        let config = WindowError::GlutinError(ErrorKind::BadConfig.into());
        assert!(retry_command(&config, false, &[manifest.path()])?.is_none());
        let oom = WindowError::GlutinError(ErrorKind::OutOfMemory.into());
        let missing = manifest.path().to_owned();
        manifest.close()?;
        assert!(retry_command(&oom, false, &[&missing])?.is_none());
        Ok(())
    }
}
