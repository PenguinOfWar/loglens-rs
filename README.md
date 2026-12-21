# loglens
A little sandbox for me to learn some hands on Rust.

100% artisanally handcrafted human slop.

## Benchmarks

### Generator Pass 1

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `target/release/generator 1000000` | 1.047 ± 0.053 |  |  |

### Generator Pass 2

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `target/release/generator 1000000` | 454.8 ± 2.3 |  |  |

### Loglens Pass 1

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `target/debug/loglens out/big.log` | 232.1 ± 1.2 |  |  |

| Command | Mean Wall Time [ms] | Change | Factor |
|:---|---:|---:|:---|
| `target/release/loglens out/big.log` | 109.8 ± 3.6 |  |  |
