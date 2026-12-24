mod proxy;

use anyhow::Result;
use clap::Parser;
use proxy::Server;

#[derive(Parser)]
#[command(version)]
enum Command {
    Query,
    Direct,
    Pac {
        #[arg(value_parser = clap::builder::NonEmptyStringValueParser::new())]
        url: String,
    },
    Global {
        server: Server,
        #[arg(short, long, default_value = "")]
        bypass: String,
    },
}

fn main() -> Result<()> {
    match Command::parse() {
        Command::Query => return proxy::query(),
        Command::Direct => proxy::set_direct(),
        Command::Pac { url } => proxy::set_pac(url),
        Command::Global { server, bypass } => proxy::set_global(server, bypass),
    }?;

    println!("success");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unusable_proxy_addresses_before_changing_settings() {
        for server in [":8080", "localhost", "localhost:0", "localhost:65536"] {
            assert!(Command::try_parse_from(["wpc", "global", server]).is_err(), "{server}");
        }
        assert!(Command::try_parse_from(["wpc", "pac", ""]).is_err());
    }

    #[test]
    fn global_accepts_ipv6_without_a_bypass_list() {
        let command = Command::try_parse_from(["wpc", "global", "[::1]:8080"]).unwrap();
        assert!(matches!(command, Command::Global { bypass, .. } if bypass.is_empty()));
    }
}
