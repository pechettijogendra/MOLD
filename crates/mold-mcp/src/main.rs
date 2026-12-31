//! mold-mcp binary entry point.
//! Runs the MCP server over stdio transport.

use mold_mcp::MoldService;
use rmcp::ServiceExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    {
        let host: Box<dyn mold_host::Introspector + Send> =
            match mold_host::windows::RealWindowsAdapter::new() {
                Ok(h) => Box::new(h) as Box<dyn mold_host::Introspector + Send>,
                Err(_) => {
                    eprintln!("mold: warning: UI Automation unavailable, falling back to FakeAdapter");
                    Box::new(mold_host::FakeAdapter::new()) as Box<dyn mold_host::Introspector + Send>
                }
            };
        let service = MoldService::new(host);
        let transport = rmcp::transport::stdio();
        service.serve(transport).await?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let host: Box<dyn mold_host::Introspector + Send> =
            Box::new(mold_host::FakeAdapter::new());
        let service = MoldService::new(host);
        let transport = rmcp::transport::stdio();
        service.serve(transport).await?;
    }
    Ok(())
}
