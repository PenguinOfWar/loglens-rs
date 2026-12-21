# Useful things for later

## Generating a random IP address and then converting and joining the fixed length array to string

```rust
use rand::RngExt;
use std::io::{Write, stdout};

let mut lock = stdout().lock();
let mut rng = rand::rng();

let ip: [u8; 4] = [
    rng.random_range(0..255),
    rng.random_range(0..255),
    rng.random_range(0..255),
    rng.random_range(0..255),
];

// ip array to period separated string
let ip_str = ip
    .iter()
    .map(|s| s.to_string())
    .collect::<Vec<String>>()
    .join(".");

writeln!(lock, "{}", ip_str).unwrap();

// can be achieved more simply with format!
format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
```
