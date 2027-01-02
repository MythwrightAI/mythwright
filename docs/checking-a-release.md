# Checking a first signed release

**Before you unpack anything or run any program from the download**, check the
list and then the archive. This includes moving from a build that knows no key.
For an update, use the [installed program](upgrading.md).

These commands were tried on Linux with OpenSSL 3.5.5 and GNU sha256sum.
We have not tested the tools supplied with Windows or macOS. If your tools
cannot verify Ed25519, stop here.

1. Get the release public keys from a second place you trust independently of
   the download page. Check that they belong to the release you intended to take.
   They are [release.ed25519.pem](release-keys/release.ed25519.pem) and
   [release.ml-dsa-65.pem](release-keys/release.ml-dsa-65.pem), and **there is no
   second place yet**. The copy in this repository shows that the download was not
   changed on its own. It does not help where somebody took over the repository.
2. Put the archive, list, signatures and both `.pem` files in a fresh folder.
   Signatures are **always both**. Stop if any file is missing or either check
   fails.
3. Set the list name to your version. Check the signatures on the list exactly
   as downloaded, without editing it or changing its line endings.

```sh
L=mythwright-0.7.0.list
test "$(wc -c < "$L.ed25519")" -eq 64 &&
test "$(wc -c < "$L.ml-dsa-65")" -eq 3309 &&
openssl pkeyutl -verify -pubin -inkey release.ed25519.pem -rawin -in "$L" -sigfile "$L.ed25519" &&
openssl pkeyutl -verify -pubin -inkey release.ml-dsa-65.pem -rawin -in "$L" -sigfile "$L.ml-dsa-65"
```

**One exception for a person checking the first install only.** If the tool
cannot check ML-DSA-65, keep both length checks and run only the Ed25519
verification. Never do this after a failed verification, for an update or for
a key change. The program and every check it makes after depend on Ed25519 alone.

Read the verified list. The release line must name Mythwright (`mythwright`)
and your chosen version. Check the archive's own SHA-256 against that list.

```sh
sha256sum --check --ignore-missing "$L"
```

Continue only if the command succeeds and **the OK line names the exact file
you will unpack**. Restore its original filename if your browser renamed it.
Unpack that file and run `./mw install` from the unpacked folder on Linux.
