use crate::integration::TestManager;

mod bundle_jvm;
mod upload;

#[test]
fn command_debug_files_help() {
    TestManager::new().register_trycmd_test("debug_files/*.trycmd");
}

#[test]
fn command_debug_files_bundle_sources_excludes_configured_paths() {
    TestManager::new()
        .register_trycmd_test(
            "debug_files/excluded_source_paths/debug_files-bundle_sources-excluded-source-paths.trycmd",
        )
        .env("SENTRY_DIF_EXCLUDED_SOURCE_PATHS", "**/obj/Release/**");
}

#[cfg(not(windows))]
#[test]
fn command_debug_files_not_windows() {
    TestManager::new().register_trycmd_test("debug_files/not_windows/*.trycmd");
}

#[cfg(windows)]
#[test]
fn command_debug_files_windows() {
    TestManager::new().register_trycmd_test("debug_files/windows/*.trycmd");
}
