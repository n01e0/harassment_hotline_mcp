use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "harassment-hotline-mcp")]
#[command(about = "Harassment hotline MCP server", version)]
pub struct Cli {
    /// Run with stdio transport
    #[arg(long, conflicts_with = "http")]
    pub stdio: bool,
    /// Run with HTTP transport
    #[arg(long, conflicts_with = "stdio")]
    pub http: bool,
    /// HTTP bind port (used with --http)
    #[arg(long, default_value_t = 8080)]
    pub port: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunMode {
    Stdio,
    Http { port: u16 },
}

impl Cli {
    pub fn into_mode(self) -> RunMode {
        if self.http {
            RunMode::Http { port: self.port }
        } else {
            RunMode::Stdio
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_stdio() {
        let cli = Cli::parse_from(["app"]);
        assert_eq!(cli.into_mode(), RunMode::Stdio);
    }

    #[test]
    fn http_mode_with_port() {
        let cli = Cli::parse_from(["app", "--http", "--port", "9000"]);
        assert_eq!(cli.into_mode(), RunMode::Http { port: 9000 });
    }

    #[test]
    fn explicit_stdio_mode() {
        let cli = Cli::parse_from(["app", "--stdio"]);
        assert_eq!(cli.into_mode(), RunMode::Stdio);
    }
}
