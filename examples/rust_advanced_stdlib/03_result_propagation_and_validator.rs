fn parse_positive_int(s: String) -> Result<i32, String> {
    let trimmed: String = s.trim().to_string();
    if trimmed.is_empty() {
        return Err(String::from("empty_token"));
    }
    let mut val: i32 = 0;
    for ch in trimmed.chars() {
        if !ch.is_ascii_digit() {
            return Err(format!("invalid_char:{}", ch));
        }
        val = val * 10 + ((ch as i32) - ('0' as i32));
    }
    if val <= 0 {
        return Err(String::from("non_positive"));
    }
    Ok(val)
}

fn validate_port(raw: String) -> Result<i32, String> {
    let port: i32 = parse_positive_int(raw)?;
    if port < 1024 || port > 65535 {
        return Err(format!("port_out_of_range:{}", port));
    }
    Ok(port)
}

fn validate_endpoint(spec: String) -> Result<(String, i32), String> {
    let parts: Vec<&str> = spec.split(':').collect();
    if parts.len() != 2 {
        return Err(format!("bad_format:{}", spec));
    }
    let host: String = parts[0].trim().to_string();
    if host.is_empty() {
        return Err(String::from("empty_host"));
    }
    let port: i32 = validate_port(parts[1].to_string())?;
    Ok((host, port))
}

fn process_batch(specs: &Vec<String>) -> Result<i32, String> {
    let mut sum: i32 = 0;
    for s in specs {
        let (host, port) = validate_endpoint(s.clone())?;
        println!("valid {}:{}", host, port);
        sum += port;
    }
    Ok(sum)
}

fn main() {
    let good: Vec<String> = vec![
        String::from(" localhost : 8080 "),
        String::from("api.oxide.dev:4430"),
    ];
    match process_batch(&good) {
        Ok(total) => println!("batch_ok total={}", total),
        Err(e) => println!("batch_err {}", e),
    }

    let probes: Vec<String> = vec![
        String::from("db:80"),
        String::from(":9000"),
        String::from("cache:99x"),
        String::from("noport"),
        String::from("worker:9090"),
    ];
    for p in &probes {
        let r: Result<(String, i32), String> = validate_endpoint(p.clone());
        if let Ok(pair) = r {
            println!("probe_ok {} {}", pair.0, pair.1);
        } else if let Err(msg) = r {
            println!("probe_err {}", msg);
        }
    }

    let fallback: i32 = validate_port(String::from("12")).unwrap_or(8080);
    println!("fallback={} is_ok={}", fallback, validate_port(String::from("3000")).is_ok());
}
