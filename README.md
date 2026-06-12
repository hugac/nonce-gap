# nonce-gap

Reads a JSONL transaction log and reports nonce gaps for one account address.

```
cargo run -- txs.jsonl --address 0xabc
```

Input lines need `address` and `nonce` fields. Duplicate nonces are collapsed before checking order. Exit code 2 means bad arguments; exit code 1 means the log could not be read or parsed.