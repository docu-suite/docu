# Office crypto guide

Use `docu-crypto decrypt` when you know the password and need a decrypted file. Use `docu-crypto brute-pass` to identify the encryption scheme, test password candidates, or [recover a password with hashcat](#password-recovery-with-hashcat) when the scheme supports it. It tries explicit words first, then searches the configured character set.

For installation, see the [quick start](../README.md#quick-start). Both commands print a successful password in plain text; handle saved logs accordingly.

## Known password decryption

When the password is already known, `decrypt` writes a complete decrypted document for encrypted OOXML packages, the supported Word 95 XOR layout, and PowerPoint RC4 CryptoAPI presentations:

```sh
docu-crypto decrypt sample.xlsx --password infected --output sample.decrypted.xlsx
docu-crypto decrypt sample95.doc --password infected --output sample95.decrypted.doc
docu-crypto decrypt sample.ppt --password 123456 --output sample.decrypted.ppt
```

OOXML decryption restores the ZIP package. Binary output preserves unrelated CFB streams; it does not sanitize unused space. Word 95 support is limited to the Windows XOR layout. PowerPoint support includes persist objects, supported picture records, and encrypted summary properties. Unsupported layouts return an error.

Complete binary XLS and Word 97-2003 file output is not implemented in this CLI; password verification and existing workbook-stream decryption remain available. Decryption does not make malicious documents safe.

## Word XOR obfuscation examples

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

## Password recovery with hashcat

`docu-crypto` reads the encrypted document and exports its verifier. hashcat tests password candidates against that verifier; it does not need the document itself. Use the `mode:` printed by `docu-crypto`, not the file extension. If no export is available (as with Word XOR above), stay with `docu-crypto`.

### Excel RC4 example

The [BIFF8 workbook in docu-set](https://github.com/docu-suite/docu-set/blob/master/tests/public/0f237a64ff686766f47ec95d4cda2180ec40edc9ec5d625be4194b991eaacc9a/case.yml) has the published password `encrypted`. The commands below use a POSIX shell and refer to the encrypted workbook as `sample.xls`.

**1. Get the hash.** Limit the built-in search to one candidate so that `docu-crypto` prints the export and returns quickly:

```sh
docu-crypto brute-pass sample.xls --charset x --min-len 1 --max-len 1 --no-progress
```

```text
scheme: XLS BIFF8 RC4
mode: 9700
hash: $oldoffice$0*6fc2f6be3c82f40114bbc41c5624ca4c*b8e0b5485506e79c7dbcb18e7f6b0e36*7275a5a1c02e8e55b20c6d5e976eb621
```

The nonzero exit status here means the candidate `x` did not match. The printed hash is still valid.

**2. Test a wordlist with hashcat.** Put only the value after `hash:` in the hash file. The single quotes below preserve the literal `$` and `*` characters. This demo deliberately includes the published password in its wordlist.

```sh
work_dir="$(mktemp -d)"
printf '%s\n' '$oldoffice$0*6fc2f6be3c82f40114bbc41c5624ca4c*b8e0b5485506e79c7dbcb18e7f6b0e36*7275a5a1c02e8e55b20c6d5e976eb621' > "$work_dir/excel.hash"
printf '%s\n' spreadsheet encrypted > "$work_dir/words.txt"

hashcat -m 9700 -a 0 "$work_dir/excel.hash" "$work_dir/words.txt" --potfile-path "$work_dir/demo.pot"
hashcat -m 9700 --show --outfile-format 2 "$work_dir/excel.hash" --potfile-path "$work_dir/demo.pot"
```

The second command prints `encrypted`. For a different document, use its own export, mode, and candidate list.

**3. Verify the password against the original workbook.** The expected line is `found password: encrypted`. The XLM tracer can then read the encrypted workbook directly; it does not write a decrypted XLS file.

```sh
docu-crypto brute-pass sample.xls --word encrypted --charset x --min-len 1 --max-len 1 --no-progress
docu-xlm trace sample.xls --password encrypted
```

### Word RC4 example

The [Word 97-2003 case in docu-set](https://github.com/docu-suite/docu-set/blob/master/tests/public/27448002fe365f2297bb76904181c1919b0ac8363be209f748d6b20e5a8b8cce/case.yml) also uses mode `9700`. The same wordlist procedure works with its own verifier. For this RC4 scheme, hashcat also offers a two-stage route: mode `9710` recovers five bytes of key material, then mode `9720` tests password candidates against that key. **The intermediate key is not a document password.**

Get the Word verifier and prepare a fresh directory:

```sh
docu-crypto brute-pass sample.doc --charset x --min-len 1 --max-len 1 --no-progress
```

```sh
work_dir="$(mktemp -d)"
printf '%s\n' '$oldoffice$0*f5dd11d315339dac7620c39905025521*5b4b5058b8ce5251c0c290b474544640*78698b360b07002ee1e49caa80dee60f' > "$work_dir/word.hash"
printf '%s\n' spreadsheet encrypted > "$work_dir/words.txt"
```

**Stage 1 (optional for this demo).** Searching the five-byte key space can take time. The output format `1,3` writes the original hash and the key in hex, separated by a colon, exactly as stage 2 expects:

```sh
hashcat -m 9710 -a 3 "$work_dir/word.hash" '?b?b?b?b?b' --potfile-disable \
  --outfile "$work_dir/word-stage2.hash" --outfile-format 1,3
```

To try stage 2 without the full search, use the recorded result for **this Word document only**:

```sh
printf '%s:%s\n' "$(cat "$work_dir/word.hash")" b8dc5c65e2 > "$work_dir/word-stage2.hash"
```

**Stage 2.** Use the combined record as hashcat's input, then verify the reported candidate with `docu-crypto`:

```sh
hashcat -m 9720 -a 0 "$work_dir/word-stage2.hash" "$work_dir/words.txt" --potfile-path "$work_dir/demo.pot"
hashcat -m 9720 --show --outfile-format 2 "$work_dir/word-stage2.hash" --potfile-path "$work_dir/demo.pot"
docu-crypto brute-pass sample.doc --word encrypted --charset x --min-len 1 --max-len 1 --no-progress
```

These examples use MD5 + RC4 (`$oldoffice$0`). Office CryptoAPI RC4 uses a different mode family: `9800` for direct recovery and `9810`/`9820` for the supported `$oldoffice$3` collider variant. See [hashcat's Office mode examples](https://hashcat.net/wiki/doku.php?id=example_hashes) and its [output format reference](https://hashcat.net/wiki/doku.php?id=hashcat#options).
