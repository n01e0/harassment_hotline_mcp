# harassment_hotline_mcp

## Install

### cargo

```bash
cargo install harassment_hotline_mcp
```


### docker

```
docker pull ghcr.io/n01e0/harassment_hotline_mcp:latest
```

## Usage

### stdio

```bash
harassment_hotline_mcp --stdio
```

### HTTP

```bash
harassment_hotline_mcp --http --port 8080
```

## Tools

### advise

input:

```json
{
  "consultation": "<string>"
}
```

output:

```json
{
  "consultation": "<string>",
  "answer": "<string>"
}
```

## Codex CLI setting

```
codex mcp add harassment_hotline_mcp -- harassment_hotline_mcp --stdio
```

## Claude Code setting

```
claude mcp add --transport stdio harassment_hotline_mcp harassment_hotline_mcp --stdio
```
