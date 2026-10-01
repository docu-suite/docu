# Office Crypto Guide

`docu-crypto` recovers simple Office document passwords and prints hashcat exports for supported Office crypto schemes. The command should be used as the first step because it identifies the scheme and validates any recovered password with the parser-side verifier.

Build the tool:

```sh
cargo build -p docu --bin docu-crypto
```

## Known Password Decryption

When the password is already known, `decrypt` writes a complete decrypted document for encrypted OOXML packages, the supported Word 95 XOR layout, and PowerPoint RC4 CryptoAPI presentations:

```sh
docu-crypto decrypt sample.xlsx --password infected --output sample.decrypted.xlsx
docu-crypto decrypt sample95.doc --password infected --output sample95.decrypted.doc
docu-crypto decrypt sample.ppt --password 123456 --output sample.decrypted.ppt
```

OOXML decryption unwraps `EncryptionInfo`/`EncryptedPackage` into ZIP bytes. Binary documents are updated in a CFB copy, preserving unrelated streams and document offsets; existing slack is not sanitized. Word 95 support covers the Windows `nFib=0x0068` layout with zero reserved FIB bytes at 36..52 and no auxiliary document streams. It clears `fEncrypted` and the verifier after applying Method 2 XOR to the document body and encrypted Word 95 FIB fields.

PowerPoint decryption includes persist objects, the `Pictures` stream, and encrypted summary properties. Picture headers, UIDs, tags/metafile headers, and payloads each restart RC4 with block number zero. Direct EMF, WMF, PICT, JPEG, PNG, DIB and TIFF BLIPs are supported; `OfficeArtFBSE` wrappers and encrypted-property nested storages/non-property auxiliary streams are explicitly unsupported. A real PNG fixture validates every PNG chunk CRC; other BLIP layouts have synthetic boundary tests. No Office rendering validation is claimed. Unsupported layouts return an error rather than a partially decrypted file.

Complete binary XLS and Word 97-2003 file output is not implemented in this CLI; password verification and existing workbook-stream decryption remain available. Decryption does not make malicious documents safe.

## Word XOR Obfuscation Examples

Word 95-and-earlier password-to-open protection uses `[MS-DOC]` XOR obfuscation with the `[MS-OFFCRYPTO]` Method 2 verifier stored in `FibBase.lKey`. Later Word 97-2003 binary documents may also set `FibBase.fObfuscated` and store the same Method 2 verifier family in `lKey`. `docu-crypto brute-pass` can validate explicit guesses and use the normal threaded charset search, but there is no hashcat export for this scheme.

```sh
docu-crypto brute-pass sample_95_encrypted.doc \
  --word infected --min-len 1 --max-len 1 --charset x --no-progress
```

Expected useful lines:

```text
scheme: Word 95 XOR obfuscation
mode: unavailable for this encryption scheme
found password: infected
```

Public `FibBase.fObfuscated` sample:

```text
docu-set/tests/public/7d31ed37ce8db81b510b57493041de05240856717568512ea0d2de9ebf0ef818
```

Run an explicit-word check with the published password. Method 2 verification uses the documented 15-byte password truncation, so the full phrase validates against the stored verifier:

```sh
docu-crypto brute-pass 7d31ed37ce8db81b510b57493041de05240856717568512ea0d2de9ebf0ef818 \
  --word myhovercraftisfullofeels --min-len 1 --max-len 1 --charset x --no-progress
```

Expected useful lines:

```text
scheme: Word XOR obfuscation
mode: unavailable for this encryption scheme
found password: myhovercraftisfullofeels
```

## Word RC4 Example

Corpus case:

```text
docu-set/tests/public/27448002fe365f2297bb76904181c1919b0ac8363be209f748d6b20e5a8b8cce
```

Run a small `docu-crypto` attempt. This intentionally does not try the full default `0123456789abcdefghijklmnopqrstuvwxyz` length `1..10` search, because that space is too large for routine RC4 work. It still prints the scheme and hashcat export:

```sh
docu-crypto brute-pass 27448002fe365f2297bb76904181c1919b0ac8363be209f748d6b20e5a8b8cce \
  --word VelvetSweatshop --word infected --word password \
  --min-len 1 --max-len 1 --charset x --no-progress
```

Expected useful lines:

```text
scheme: Word 97-2003 RC4
mode: 9700
hash: $oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f
Error: no password found in 1 candidates
```

Try a direct hashcat dictionary attack:

```sh
work_dir="$(mktemp -d)"
mkdir -p "$work_dir/hashcat"
printf '%s\n' '$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f' \
  > "$work_dir/hashcat/word-9700.hash"
printf '%s\n' encrypted > "$work_dir/hashcat/words.txt"
hashcat -m 9700 -a 0 "$work_dir/hashcat/word-9700.hash" \
  "$work_dir/hashcat/words.txt"
hashcat -m 9700 --show "$work_dir/hashcat/word-9700.hash"
```

Expected result:

```text
$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f:encrypted
```

For the longer hashcat collider flow, first recover the five-byte collider material. Mode `9710` output is not the password:

```sh
hashcat -m 9710 -a 3 "$work_dir/hashcat/word-9700.hash" \
  '?b?b?b?b?b' \
  --outfile "$work_dir/hashcat/word-9710.out" \
  --outfile-format 3
```

For this corpus sample the stage-1 output is:

```text
$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f:b8dc5c65e2
```

Feed `<hash>:<stage1-hex>` into mode `9720` to recover the real password:

```sh
printf '%s\n' '$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f:b8dc5c65e2' \
  > "$work_dir/hashcat/word-9720.hash"
hashcat -m 9720 -a 0 "$work_dir/hashcat/word-9720.hash" \
  "$work_dir/hashcat/words.txt"
hashcat -m 9720 --show "$work_dir/hashcat/word-9720.hash"
```

Expected result:

```text
$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f:b8dc5c65e2:encrypted
```

Always validate the recovered password with `docu-crypto`:

```sh
docu-crypto brute-pass 27448002fe365f2297bb76904181c1919b0ac8363be209f748d6b20e5a8b8cce --word encrypted \
  --min-len 1 --max-len 1 --charset x --no-progress
```

## Excel RC4 Example

Corpus case:

```text
docu-set/tests/public/0f237a64ff686766f47ec95d4cda2180ec40edc9ec5d625be4194b991eaacc9a
```

Run a small `docu-crypto` attempt to get the hashcat export after common words miss:

```sh
docu-crypto brute-pass 0f237a64ff686766f47ec95d4cda2180ec40edc9ec5d625be4194b991eaacc9a \
  --word VelvetSweatshop --word infected --word password \
  --min-len 1 --max-len 1 --charset x --no-progress
```

Expected useful lines:

```text
scheme: XLS BIFF8 RC4
mode: 9700
hash: $oldoffice$0*6fc2f6be3c82f40114bbc41c5624ca4c*b8e0b5485506e79c7dbcb18e7f6b0e36*7275a5a1c02e8e55b20c6d5e976eb621
Error: no password found in 1 candidates
```

Crack with hashcat:

```sh
printf '%s\n' '$oldoffice$0*6fc2f6be3c82f40114bbc41c5624ca4c*b8e0b5485506e79c7dbcb18e7f6b0e36*7275a5a1c02e8e55b20c6d5e976eb621' \
  > "$work_dir/hashcat/excel-9700.hash"
hashcat -m 9700 -a 0 "$work_dir/hashcat/excel-9700.hash" \
  "$work_dir/hashcat/words.txt"
hashcat -m 9700 --show "$work_dir/hashcat/excel-9700.hash"
```

Expected result:

```text
$oldoffice$0*6fc2f6be3c82f40114bbc41c5624ca4c*b8e0b5485506e79c7dbcb18e7f6b0e36*7275a5a1c02e8e55b20c6d5e976eb621:encrypted
```

Validate and then use the password in the XLM tracer:

```sh
docu-crypto brute-pass 0f237a64ff686766f47ec95d4cda2180ec40edc9ec5d625be4194b991eaacc9a --word encrypted \
  --min-len 1 --max-len 1 --charset x --no-progress
docu-xlm trace 0f237a64ff686766f47ec95d4cda2180ec40edc9ec5d625be4194b991eaacc9a --password encrypted
```

The Excel case uses the same `9700` family as the Word example, so the optional `9710`/`9720` collider flow is identical: replace the Word hash with the Excel hash, run `9710` to get `<stage1-hex>`, then feed `<hash>:<stage1-hex>` to `9720`.

## Notes

- `docu-crypto brute-pass` is useful even when brute force is not: it prints the scheme, validates explicit guesses, and emits a hashcat-ready hash when supported.
- Do not treat `9710`/`9810` output as a password. It is collider key material for the second stage.
- Revalidate any hashcat result with `docu-crypto brute-pass --word <password>`.
- Hashcat modes `9700`/`9710`/`9720` cover classic Office RC4. CryptoAPI RC4 exports use `9800` and may support `9810`/`9820` depending on the exact `$oldoffice$3/$4` variant.
