# address-checksum

Small Rust CLI I built while learning how EIP-55 mixed-case checksums work. I use it to check Ethereum addresses before they land in CSV exports.

## What it does

- Reads one hex address, with or without `0x`.
- Lowercases the address, hashes it with Keccak-256, and uppercases hex letters whose hash nibble is 8 or higher.
- Prints the checksummed address on one line.
- Keeps `0`-`9` unchanged.
- Uses only the Rust standard library.

## Usage

```sh
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

The `0x` prefix is optional:

```sh
cargo run -- checksum fb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

## Edge cases

- Empty input returns `AddressError::Empty`.
- Anything other than 40 hex characters returns `AddressError::InvalidLength`.
- Non-hex characters return `AddressError::InvalidHex` with the byte and position.
- Uppercase hex input is accepted and normalized before hashing.

## Notes and limits

- This is a checksum tool, not a wallet. It does not validate whether an address exists on chain.
- It checks one address per run. Batch CSV input is not implemented yet.
- Keccak-256 is implemented locally because the project has no dependencies.

## Tests

```sh
cargo test
```
