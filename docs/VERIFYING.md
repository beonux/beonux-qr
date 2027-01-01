<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Check who signed it

The owner signs what enters a release branch, with one of the SSH keys in [KEYS.asc](../KEYS.asc). A signed merge covers the commits below it, which may have no signature of their own. Compare the keys with the signing keys that GitHub gives for the owner:

```sh
curl -s https://api.github.com/users/sebastienrousseau/ssh_signing_keys
```

Then let git check a commit against the file:

```sh
git -c gpg.ssh.allowedSignersFile=KEYS.asc verify-commit HEAD
```

Good looks like `Good "git" signature for sebastienrousseau@users.noreply.github.com`.

Night branches (`night/…`) hold work in progress and are not signed.

## A release

Each release has three things to check, from the next one on. The tag:

```sh
git -c gpg.ssh.allowedSignersFile=KEYS.asc verify-tag v0.0.10
```

The files, in the folder where they are:

```sh
sha256sum -c SHA256SUMS
```

And that GitHub built them from this repository:

```sh
gh attestation verify qrc-0.0.10.tar.gz --repo beonux/beonux-qr
```
