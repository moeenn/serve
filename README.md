## Static file server

A simple static file server.

### Usage

```bash
Usage: serve [OPTIONS]

Options:
  -d, --dir <DIR>    [default: .]
  -p, --port <PORT>  [default: 3000]
  -h, --help         Print help
```

### Installation

```bash
$ cargo build --release
$ mv -v ./target/release/serve ~/.local/bin/
```
