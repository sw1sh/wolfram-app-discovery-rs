use wolfram_app_discovery::{build_scripts, WolframApp};

#[test]
fn test_wstp_compiler_additions_directory_discovery() {
    // This test is intended to reproduce the issue where WSTP compiler additions directory
    // cannot be found, which causes a panic in wstp-sys/build.rs.
    
    // 1. Try to find the default WolframApp.
    let _app = match WolframApp::try_default() {
        Ok(app) => Some(app),
        Err(err) => {
            eprintln!("WolframApp::try_default() failed: {}", err);
            None
        }
    };

    // 2. Try to discover the WSTP compiler additions directory.
    //    If app is None, this will rely on environment variables.
    //    If app is Some, it should use the app.
    let result = build_scripts::wstp_compiler_additions_directory(None);

    match result {
        Ok(discovery) => {
            println!("Successfully discovered WSTP compiler additions directory: {:?}", discovery.into_path_buf());
        },
        Err(err) => {
            panic!("Failed to discover WSTP compiler additions directory: {:?}", err);
        }
    }
}
