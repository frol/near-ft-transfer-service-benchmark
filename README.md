# FT Transfer Benchmark

A concurrent transfer benchmarking tool for NEAR protocol fungible tokens.

## Description

This tool benchmarks FT (Fungible Token) transfer performance by sending multiple concurrent transfer requests to a local server. It measures the time taken to complete a batch of transfers and helps identify performance bottlenecks.

## Installation

### Prerequisites

- A local NEAR transfer server running on `http://127.0.0.1:3030`

### Build

```bash
cargo build --release
```

## Usage

Run the benchmark:

```bash
cargo run --release
```

The tool will:
- Send 1000 concurrent transfer requests
- Use a buffer of 100 concurrent connections
- Measure total execution time
- Display responses and errors

## Configuration

Modify the following parameters in `src/main.rs`:

- `server_url`: The target server endpoint (default: `http://127.0.0.1:3030`)
- `user_id`: The base user account ID (default: `frol8.testnet`)
- Transfer count: Adjust the range `0..1000` for the number of transfers
- Concurrency level: Change `buffer_unordered(100)` for different concurrency

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
