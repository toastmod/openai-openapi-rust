# openai-openapi-rust



**Note:** The `openapi-to-rust` tool was used to generate this code and only includes specs under the `Chat` tag. It can be easily recreated and is just here for my personal use. If you want to access the rest of the openai-openapi spec then clone this and see [Configuration](#configuration).

The generator output is understandably verbose, and without selecting specific tage compilation and caching will... uh... crash vscode... This code should be treated as a sys crate would, I will not be making an abstraction library on top of this.

See src/lib.rs for example usage.

## Features
- Generates Rust client code from OpenAPI specifications.
- Supports asynchronous operations.
- Uses `reqwest` for HTTP client functionality.

## Dependencies
The project relies on the following key dependencies:
- `reqwest`: For making HTTP requests.
- `serde` and `serde_json`: For serialization and deserialization.
- `tokio`: For asynchronous runtime.
- `openapi-to-rust`: The core tool for code generation.

## Configuration
To customize the generated client, modify `openapi-to-rust.toml` to add desired operations under the `[client]` section. To see available tags, use the command:
```bash
openapi-to-rust server list
```

Refer to [this documentation](https://github.com/gpu-cli/openapi-to-rust#select-only-the-client-operations-you-use) for better info.

## Build
The project can be built using the standard Cargo build process:

```bash
cargo build
```
