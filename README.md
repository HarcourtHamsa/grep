# grep

`grep` is a lightweight, **persistent key-value store** implemented in Rust. It provides a simple client-server interface over TCP and supports concurrent requests while ensuring data durability across restarts.

## 🔍 Overview

The project consists of a server component that maintains a JSON-backed database and a client that interacts with it using `GET`, `SET`, and `DELETE` commands. The server handles multiple connections simultaneously and writes updates to disk, guaranteeing that the data survives crashes and restarts.

## 🚀 Features

- 📦 Simple key-value API (`GET`, `SET`, `DELETE`)
- 💾 Persistent storage using a JSON file (`database/db.json`)
- 🔁 Thread-safe, concurrent request handling
- 🧩 Minimal dependencies and lightweight design
- 🛠 Written in Rust with a focus on safety and performance

## 📁 Project Structure

```
├── Cargo.toml         # Rust package manifest
├── README.md          # This file
├── src/               # Source code
│   ├── client.rs      # Command-line client
│   ├── server.rs      # TCP server implementation
│   ├── database.rs    # In-memory database logic
│   ├── util.rs        # Utility functions and helpers
│   └── main.rs        # Entry point (selects client or server)
└── database/
    └── db.json        # Persistent data store (created at runtime)
```

## 🛠️ Getting Started

### Requirements

- Rust toolchain (recommended via [rustup](https://rustup.rs))
- Network access (for client/server communication)

### Building

```bash
# Clone the repository if you haven't already
git clone <repo-url> grep
cd grep

# Build the project
cargo build --release
```

### Running the Server

```bash
# start the server on the default port (4000)
./target/release/grep server

# or specify a port
./target/release/grep server 8080
```

The server will create `database/db.json` if it doesn't exist and begin listening for client connections.

### Using the Client

```bash
# basic GET command
./target/release/grep client GET mykey

# set a value
./target/release/grep client SET mykey "some value"

# delete a key
./target/release/grep client DELETE mykey
```

By default the client connects to `127.0.0.1:4000`; you may supply a host:port as the last argument.

## 🧪 Examples

1. Start the server:
   ```bash
   ./target/release/grep server
   ```
2. From another terminal, set a key:
   ```bash
   ./target/release/grep client SET greeting "hello world"
   ```
3. Retrieve it:
   ```bash
   ./target/release/grep client GET greeting
   # output: hello world
   ```
4. Delete the key:
   ```bash
   ./target/release/grep client DELETE greeting
   ```

## 🧾 Persistence

Data is stored in a simple JSON object located at `database/db.json`. The server writes the file after each modifying command, and reloads it on startup. If the file is corrupted or missing, an empty database will be created.

## 📦 Packaging

You can distribute the compiled binary found in `target/release/grep`. Alternatively, use `cargo install --path .` to install it locally.

## 📄 License

This project is released under the MIT License. See [LICENSE](LICENSE) for details.

---

Happy hacking! 🦀
