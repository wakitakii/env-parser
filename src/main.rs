use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

pub struct EnvParser {
    vars: HashMap<String, String>,
}

impl EnvParser {
    pub fn new() -> Self {
        EnvParser {
            vars: HashMap::new(),
        }
    }

    pub fn load_from_file<P: AsRef<Path>>(&mut self, path: P) -> Result<(), String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        for line in content.lines() {
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            if let Some(pos) = line.find('=') {
                let key = line[..pos].trim().to_string();
                let value = line[pos + 1..].trim().to_string();

                let value = self.expand_value(&value);
                self.vars.insert(key, value);
            }
        }

        Ok(())
    }

    pub fn load_from_env(&mut self) {
        for (key, value) in env::vars() {
            self.vars.insert(key, value);
        }
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.vars.get(key)
    }

    pub fn get_or(&self, key: &str, default: &str) -> String {
        self.vars.get(key).cloned().unwrap_or_else(|| default.to_string())
    }

    pub fn set(&mut self, key: String, value: String) {
        self.vars.insert(key, value);
    }

    pub fn all(&self) -> &HashMap<String, String> {
        &self.vars
    }

    fn expand_value(&self, value: &str) -> String {
        let mut result = value.to_string();

        for (key, val) in &self.vars {
            let pattern = format!("${{{}}}", key);
            result = result.replace(&pattern, val);

            let pattern = format!("${}", key);
            result = result.replace(&pattern, val);
        }

        result
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: env-parser <.env file>");
        std::process::exit(1);
    }

    let mut parser = EnvParser::new();

    if let Err(e) = parser.load_from_file(&args[1]) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    for (key, value) in parser.all() {
        println!("{}={}", key, value);
    }
}
