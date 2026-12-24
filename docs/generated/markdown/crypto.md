# blasto:crypto

Hash, lock, sign and encode text, and make random values.

Example: `sha256Bytes(Bytes.fromString("Tea"))`

Native: yes. Workers: yes. WASI: no. Browser: no.

## sha256Bytes

`sha256Bytes(data: bytes): string`

Return the SHA-256 fingerprint of raw bytes as lowercase hex.

Example: `sha256Bytes(Bytes.fromString("Tea"))`

## sha256

`sha256(text: string): string`

Return a SHA-256 fingerprint as 64 lowercase hex digits.

Example: `sha256("Tea")`

## sha512

`sha512(text: string): string`

Return a SHA-512 fingerprint as 128 lowercase hex digits.

Example: `sha512("Tea")`

## hmacSha256

`hmacSha256(text: string): string`

Return an HMAC-SHA256 code as 64 lowercase hex digits.

Example: `hmacSha256("Tea", { keyEnv: "NOTE_KEY" })`

## verifyHmacSha256

`verifyHmacSha256(text: string, macHex: string): boolean`

Return true if the HMAC matches and false if not.

Example: `verifyHmacSha256("Tea", hmacSha256("Tea", { keyEnv: "NOTE_KEY" }), { keyEnv: "NOTE_KEY" })`

## encrypt

`encrypt(plaintext: string): string`

Lock text with AES-GCM and return base64.

Example: `encrypt("No nuts, please", { keyEnv: "NOTE_KEY" })`

## decrypt

`decrypt(encrypted: string): string`

Open text locked by encrypt. Fail if the text or key is wrong.

Example: `decrypt(encrypt("Tea", { keyEnv: "NOTE_KEY" }), { keyEnv: "NOTE_KEY" })`

## hashPassword

`hashPassword(password: string): string`

Return an Argon2id password hash. Native programs and servers only.

Example: `hashPassword("mint tea at noon")`

## verifyPassword

`verifyPassword(password: string, hash: string): boolean`

Return true if the password matches the saved hash. Native programs and servers only.

Example: `verifyPassword("mint tea at noon", hashPassword("mint tea at noon"))`

## randomBytes

`randomBytes(count: u32): string`

Return random bytes as lowercase hex, two digits for each byte.

Example: `randomBytes(8)`

## randomUuid

`randomUuid(): string`

Return a random version 4 ID.

Example: `randomUuid()`

## base64Encode

`base64Encode(text: string): string`

Encode text as base64.

Example: `base64Encode("Tea")`

## base64Decode

`base64Decode(encoded: string): string`

Decode base64 text.

Example: `base64Decode("VGVh")`

## base64UrlEncode

`base64UrlEncode(text: string): string`

Encode text as web-safe base64.

Example: `base64UrlEncode("Tea")`

## base64UrlDecode

`base64UrlDecode(encoded: string): string`

Decode web-safe base64 text.

Example: `base64UrlDecode("VGVh")`

## hexEncode

`hexEncode(text: string): string`

Encode text as lowercase hex.

Example: `hexEncode("Tea")`

## hexDecode

`hexDecode(encoded: string): string`

Decode hex text.

Example: `hexDecode("546561")`
