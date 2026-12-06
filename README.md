# Extism Rust PDK Plugin

See more documentation at https://github.com/extism/rust-pdk and
[join us on Discord](https://extism.org/discord) for more help.


# Compile command:
cargo build --target wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release

# Test plugin
## Infos
extism call target/wasm32-unknown-unknown/debug/rust_pdk_template.wasm infos

## Process

## Exemple input

### capabilities
Get-Content -Raw -Path .\capabilities.json | extism call target\wasm32-unknown-unknown\debug\plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi get_convert_capabilities --stdin
cat ./capabilities.json | extism call ./target/wasm32-unknown-unknown/debug/plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi get_convert_capabilities --stdin

The plugin exposes an optional `maxConcurrentJobs` setting. When set, it overrides
the remote converter's `maxConcurrentJobs` capability before returning capabilities
to Redseat. Leave it empty to use the remote value; set it to `0` for unlimited.
```json
{
  "kind": {
    "type": "url"
  },
  "login": "http://localhost:8000",
  "password": "xxxxxx",
  "settings": {}
}

```

### submit job
Get-Content -Raw -Path .\job.json | extism call target\wasm32-unknown-unknown\debug\plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert --stdin
cat ./job.json | extism call ./target/wasm32-unknown-unknown/debug/plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert --stdin
```json
{
  "job": {
    "source": {
      "url": "https://test-videos.co.uk/vids/bigbuckbunny/mp4/h264/1080/Big_Buck_Bunny_1080_10s_5MB.mp4"
    },
    "request": {
      "id": "job-001",
      "codec": "H265",
      "crf": 32
    }
  },
  "credentials": {
      "kind": {
        "type": "url"
      },
      "login": "http://localhost:8000",
      "password": "xxxxxx",
      "settings": {}
  }
}
```
### status job
Get-Content -Raw -Path .\status.json | extism call target\wasm32-unknown-unknown\debug\plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert_status --stdin
cat ./status.json | extism call ./target/wasm32-unknown-unknown/debug/plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert_status --stdin
```json
{
  "jobId": "job-001",
  "credentials": {
      "kind": {
        "type": "url"
      },
      "login": "http://localhost:8000",
      "password": "xxxxxx",
      "settings": {}
  }
}
```
### download job
Get-Content -Raw -Path .\status.json | extism call target\wasm32-unknown-unknown\debug\plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert_link --stdin
cat ./status.json | extism call ./target/wasm32-unknown-unknown/debug/plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert_link --stdin
```json
{
  "jobId": "job-001",
  "credentials": {
      "kind": {
        "type": "url"
      },
      "login": "http://localhost:8000",
      "password": "xxxxxx",
      "settings": {}
  }
}
```

### cancel job
`convert_cancel` calls `POST {url}/{jobId}/cancel`: `cancelled` on 200, `notfound` on 404
(a service without the route, or that no longer has the job).
Get-Content -Raw -Path .\status.json | extism call target\wasm32-unknown-unknown\debug\plugin_video_convert_generic.wasm --allow-host '*' --log-level=info --wasi convert_cancel --stdin

# What the service answers
- `{jobId}/status`: `progress` is the whole job's, from 0 to 1 (older services give 0 to 100),
  and `remaining`, the seconds left when the service can tell, is passed on to Redseat.
- `submit` refusing a job (400 or 422) gives its reason (FastAPI's `detail`) to Redseat,
  which shows it on the conversion; other errors stay generic.
