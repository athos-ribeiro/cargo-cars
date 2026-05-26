// This file should pass cosmetic discipline checks

fn process_data() {
    // Variable used immediately in following block
    let data = vec![1, 2, 3];
    for item in data {
        println!("{}", item);
    }
    
    // Variable used across multiple sections - blank line after
    let config = load_config();
    
    let result = process(&config);
    validate(&config, result);
}

fn load_config() -> Config {
    Config { value: 42 }
}

fn process(_config: &Config) -> i32 {
    42
}

fn validate(_config: &Config, _result: i32) {}

struct Config {
    value: i32,
}
