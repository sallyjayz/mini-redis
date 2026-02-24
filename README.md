# Mini Redis Proxy

A simple TCP proxy server for Redis that implements basic Redis commands (SET, GET, DEL) over a custom text protocol.

## Description

Mini Redis Proxy is a lightweight Rust application that acts as a proxy between clients and a Redis server. It listens on a TCP port for incoming connections, parses simple text-based commands, and forwards the operations to a backend Redis instance.

## Features

- **Basic Redis Commands**: Supports SET (with optional TTL), GET, and DEL operations
- **Simple Text Protocol**: Uses a straightforward text-based protocol for client communication
- **Async Architecture**: Built with Tokio for high-performance asynchronous I/O
- **Error Handling**: Proper error responses for syntax errors and Redis failures

## Architecture

The project follows a clean architecture pattern with separation of concerns:

- **Application Layer** (`application/`): Contains the Redis service logic
- **Infrastructure Layer** (`infrastructure/`): Handles TCP communication and protocol parsing

### Key Components

- `RedisService`: Wrapper around Redis client operations
- `Server`: TCP listener that handles client connections
- `Protocol`: Parser for incoming text commands

## Prerequisites

- Rust
- A running Redis server (default: localhost:6379)

## Installation

1. Clone the repository:
   ```bash
   git clone git@github.com:sallyjayz/mini-redis.git
   cd mini_redis
   ```

2. Build the project:
   ```bash
   cargo build --release
   ```

## Usage

1. Ensure Redis is running on `127.0.0.1:6379` (or update the code to point to your Redis instance)

2. Run the proxy server:
   ```bash
   cargo run
   ```

3. Connect to the proxy using a TCP client (e.g., telnet):
   ```bash
   telnet 127.0.0.1 7000
   ```

4. Send commands:
   ```
   SET mykey myvalue
   GET mykey
   SET tempkey tempvalue 10  # with TTL of 10 seconds
   DEL mykey
   ```

## Protocol

The server accepts commands in the following format:

- `SET <key> <value>` - Set a key-value pair
- `SET <key> <value> <ttl>` - Set a key-value pair with TTL in seconds
- `GET <key>` - Retrieve the value for a key
- `DEL <key>` - Delete a key

Responses:
- `OK` - Command executed successfully
- `<value>` - For GET commands
- `(nil)` - For GET when key doesn't exist
- `<number>` - For DEL (number of keys deleted)
- `ERR syntax error` - Invalid command format
- `ERR redis error` - Redis operation failed

## Dependencies

- `tokio` - Asynchronous runtime
- `redis` - Redis client library
- `thiserror` - Error handling


## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
