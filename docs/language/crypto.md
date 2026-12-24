# Hashes, encryption and random values

**Source preview.** A customer leaves a private note with an order. Lock it before you save it, and only a program with your key can read it. `blasto:crypto` does this, and it also signs messages, protects passwords and makes values that nobody can guess.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Lock a note

Save this program as `note.blasto`. It locks a note, then opens it again.

```text
import { encrypt, decrypt } from "blasto:crypto";

function main(): void {
    const locked = encrypt("No nuts, please", { keyEnv: "NOTE_KEY" });
    console.log(decrypt(locked, { keyEnv: "NOTE_KEY" }));
}
```

Build it. Make a key once with `openssl`, then run the program.

```sh
target/release/blasto build note.blasto -o note
export NOTE_KEY="$(openssl rand -base64 32)"
./note
```

It prints the note.

```text
No nuts, please
```

The first build downloads Rust packages and can take a few minutes. No AI is involved.

Print `locked` to see what you would save. It looks like random letters, and it is different each time, even for the same note. If someone changes it, `decrypt` fails instead of returning a damaged note.

Keep the key somewhere safe. Without it, nobody can open the note, including you.

## Keep the key out of the code

`keyEnv` is the name of an environment variable, never the key itself. The program reads the key when it runs. Four functions need one: `encrypt`, `decrypt`, `hmacSha256` and `verifyHmacSha256`. The compiler stops if you leave `keyEnv` out. It also stops if the text does not look like a variable name, and it does not repeat what you typed.

- `encrypt` and `decrypt` need a key of exactly 32 bytes. Write it in base64, as above, or as 64 hex digits from `openssl rand -hex 32`.
- `hmacSha256` and `verifyHmacSha256` use the variable's text as it is. Use at least 32 random characters, or the secret that a service gave you.

Use a different key for each job.

## Protect a password

Never save a password. Save its hash, which is a kind of fingerprint. You can check a password against it, but you cannot turn it back into the password.

```text
import { hashPassword, verifyPassword } from "blasto:crypto";

function main(): void {
    const saved = hashPassword("mint tea at noon");
    console.log(verifyPassword("mint tea at noon", saved));
    console.log(verifyPassword("black coffee", saved));
}
```

It prints `true`, then `false`. Both are text, so compare the answer with `=== "true"`.

The hash uses Argon2id, which is slow on purpose. That makes guessing expensive. Each hash also contains its own random salt, so two people with the same password get different hashes.

**These two functions work only in native programs and servers.** Cloudflare's Web Crypto has no Argon2id. In a Worker they fail with a reason, so a weaker hash never takes its place without you knowing.

Do not use `sha256` for passwords. It is fast, so guessing is fast too.

## Check who sent a message

A service can sign each message with a secret you both know. The signature is called an HMAC. Work it out again and compare.

```text
import { verifyHmacSha256 } from "blasto:crypto";

function trusted(message: string, code: string): boolean {
    const answer = verifyHmacSha256(message, code, { keyEnv: "ORDER_SECRET" }) ?? "false";
    return answer === "true";
}
```

Use `verifyHmacSha256` instead of comparing two codes with `===`. It takes the same time wherever the codes differ, so the timing gives no hints. The code must be 64 hex digits. If a service adds a label such as `sha256=`, remove it first.

## Make a value nobody can guess

```text
import { randomBytes, randomUuid } from "blasto:crypto";

function main(): void {
    console.log(randomBytes(16));
    console.log(randomUuid());
}
```

`randomBytes(16)` returns 16 random bytes as 32 hex digits. That suits a one-time link. `randomUuid()` returns an ID such as `3b241101-e2bb-4255-8caf-4136c566a962`. Both use your computer's secure random source, so you see new values each time.

## Write text in another alphabet

Some services accept only plain letters and digits. `base64Encode("Tea")` returns `VGVh` and `hexEncode("Tea")` returns `546561`. The matching decode functions turn them back. **This does not hide anything.** Anyone can decode it. Use `encrypt` for private text.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const note = decrypt(saved, { keyEnv: "NOTE_KEY" })) {
    console.log(note);
} else (const reason) {
    console.log(reason);
}
```

Every call can fail, even `sha256`. `blasto test` builds without extra packages, so there each call that passes the first checks fails with `crypto calls are off in tests`. Use this to test your backup.

## Use it in a Cloudflare Worker

The same calls use Web Crypto, which is built into Cloudflare. Every function works there except `hashPassword` and `verifyPassword`. A Worker and a native program with the same key can open each other's notes and check each other's codes.

Save the key as a secret, using the name from your code.

```sh
npx wrangler secret put NOTE_KEY
```

One visit can make up to 20 calls, and each crypto function counts as one. See [how a Worker makes calls](http.md#use-it-in-a-cloudflare-worker).

Your route is public. Do not return a decrypted note to every visitor.

## Function reference

| Function | Result |
| --- | --- |
| `sha256Bytes(data)` | A fingerprint of up to 1 MiB of raw bytes, as 64 lowercase hex digits. |
| `sha256(text)` | A fingerprint of the text, as 64 lowercase hex digits. |
| `sha512(text)` | A longer fingerprint, as 128 lowercase hex digits. |
| `hmacSha256(text, { keyEnv })` | A code that only someone with the key can make, as 64 lowercase hex digits. |
| `verifyHmacSha256(text, macHex, { keyEnv })` | `true` if the code matches and `false` if not. |
| `encrypt(plaintext, { keyEnv })` | The locked text in base64. |
| `decrypt(encrypted, { keyEnv })` | The original text. |
| `hashPassword(password)` | An Argon2id hash to save. Native programs and servers only. |
| `verifyPassword(password, hash)` | `true` if the password matches and `false` if not. Native programs and servers only. |
| `randomBytes(count)` | Random bytes as lowercase hex, two digits for each byte. |
| `randomUuid()` | A random ID, version 4. |
| `base64Encode(text)` and `base64Decode(encoded)` | Text to base64 and back. |
| `base64UrlEncode(text)` and `base64UrlDecode(encoded)` | Text to web-safe base64 and back. **Source preview.** |
| `hexEncode(text)` and `hexDecode(encoded)` | Text to lowercase hex and back. |

`count` is a `u32`. Every other input is a string. Every function returns a `string`.

## Limits

- Text can hold up to 1 MiB. Encoded or encrypted text can hold up to 2 MiB.
- A password can hold 1 to 1024 bytes. `randomBytes` makes 1 to 1024 bytes.
- `decrypt`, `base64Decode`, `base64UrlDecode` and `hexDecode` return text. They fail if the bytes are not UTF-8 text.
- `base64Encode` and `base64Decode` use the standard alphabet with `+`, `/` and `=` at the end. `base64UrlEncode` and `base64UrlDecode` use `-` and `_` without `=`, so the result fits in a link or a file name. Each decoder accepts only its own kind.
- `encrypt` uses AES-256-GCM. The result is base64 of a new random 12-byte nonce, then the encrypted text, then a 16-byte tag. Change the key before you lock 4 billion texts with it.
- To change a key, open each text with the old one and lock it with the new one. Keep the old key until you finish.

| Reason | What to check |
| --- | --- |
| `missing environment variable NAME` | The variable is set where the program runs. |
| `environment variable NAME must hold a 32-byte key in base64 or hex` | Make the key with one of the `openssl` commands above. |
| `the encrypted text was changed or the key is different` | You have the whole text and the key that locked it. |
| `use a code of exactly 64 hex digits` | The code has no label or spaces. |
| `use a password hash made by hashPassword` | The saved hash is complete and starts with `$argon2id$`. |
| `the password hash needs too much memory or time to check` | Another program made the hash with very high settings. |
| `the text is not valid base64` or `the text is not valid hex` | The text is complete and has no spaces. |

Reasons never include a key, a password or your text. Browser, CGI, assembly and non-desktop `--target` builds do not support these calls. See [where modules work](stdlib.md#where-modules-work).
