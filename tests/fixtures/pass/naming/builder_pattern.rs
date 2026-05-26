// This file should pass naming discipline checks

// Builder pattern with correct naming
struct ConfigBuilder {
    host: String,
    port: u16,
}

impl ConfigBuilder {
    fn new() -> Self {
        Self {
            host: String::from("localhost"),
            port: 8080,
        }
    }
    
    fn with_host(mut self, host: String) -> Self {
        self.host = host;
        self
    }
    
    fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }
    
    fn build(self) -> Result<Config, BuildError> {
        Ok(Config {
            host: self.host,
            port: self.port,
        })
    }
}

struct Config {
    host: String,
    port: u16,
}

enum BuildError {
    InvalidHost,
    InvalidPort,
}
