# Sign the Blasto packages

A signature lets someone check who made a download and that nobody changed it. Pull request and CI builds stay unsigned, so ordinary checks need no credentials. Release builds on `main` sign Mac, Linux and Windows. A version tag fails closed. If a required setting is missing, the run stops and names it. It never ships unsigned Mac, Linux or Windows files from a release.

| Platform | What gets signed | How |
| --- | --- | --- |
| Mac with Apple silicon | The `blasto` compiler | Developer ID Application certificate, then Apple notarization |
| Linux x64 | The compiler, the `.tar.gz` archive and `SHA256SUMS` | GPG |
| Windows x64 | `blasto.exe` and the MSI installer | Azure Artifact Signing |

The published 0.8.0 release has signed Windows files. Its Mac and Linux files are unsigned. Later GitHub and npm releases require signatures on all three platforms.

## Turn on signing

Finish the setup for **all three platforms** first. Then choose a workflow and run it on `main` as `blasto333`.

| Workflow | Select | Result |
| --- | --- | --- |
| [Test and package Blasto](https://github.com/blastoinc/blasto/actions/workflows/build.yml) | **sign** | Signed files to inspect. Nothing is published. |
| [Release Blasto](https://github.com/blastoinc/blasto/actions/workflows/release.yml) | **sign**, with **publish** clear | A signed rehearsal. Nothing is published. |
| [Release Blasto](https://github.com/blastoinc/blasto/actions/workflows/release.yml) | **sign** and **publish** | A public release with signed files. `github`, `npm`, `all` and `windows` fail without **sign**. |

You can also start a signed build from a terminal.

```sh
gh workflow run build.yml --repo blastoinc/blasto --ref main -f sign=true
```

The run first checks every setting. If one is missing, it **fails and names the setting** before signing anything. It never falls back to unsigned packages. The finished files are in the `signed-downloads` artifact. Other artifacts from the run, such as `native-*`, `unsigned-msi-test` and `downloads-before-gpg`, are steps along the way. Do not distribute them.

**A test signature is still public.** Signed-in GitHub users can download artifacts from this public repository. The Mac and Windows certificates show the publisher's name. Azure may charge for signatures.

## Protect the credentials

Open [Settings → Environments](https://github.com/blastoinc/blasto/settings/environments) and create these before adding any credentials.

- `blasto-mac-signing`
- `blasto-linux-signing`
- `blasto-windows-signing`, which already exists

In each one, choose **Selected branches and tags** and add a **Branch** rule for `main` only. Leave tags out. Add the settings below as **environment** secrets and variables. Avoid repository secrets, which more jobs can read.

You can add **Required reviewers**. GitHub then asks for approval twice per platform, once for the settings check and once before signing.

## Set up Mac signing

You need a paid [Apple Developer Program](https://developer.apple.com/programs/) membership and a Mac.

### Create the certificate

1. In **Keychain Access → Certificate Assistant**, choose **Request a Certificate From a Certificate Authority**. Save the request to disk.
2. As the **Account Holder**, open [Certificates](https://developer.apple.com/account/resources/certificates/list) and add a **Developer ID Application** certificate. Upload the request. Do not choose Developer ID Installer.
3. Download the certificate and open it. In Keychain Access, find it under **My Certificates** and check that a private key appears beneath it.
4. Export that entry as `DeveloperID.p12` with a strong password.

### Create the notarization key

1. As an admin, open [App Store Connect → Users and Access → Integrations](https://appstoreconnect.apple.com/access/integrations/api) and choose **Team Keys**. Individual keys do not work for notarization.
2. Create a key with the **Developer** role. Download the `.p8` file. Apple lets you download it only once.
3. Copy the **Key ID** and the **Issuer ID** from that page. Find the **Team ID** under [Membership details](https://developer.apple.com/account#MembershipDetailsCard).

### Save the Mac settings

Add these to `blasto-mac-signing`.

| Kind | Name | Value |
| --- | --- | --- |
| Secret | `MACOS_CERTIFICATE_P12` | The `.p12` file encoded as base64 |
| Secret | `MACOS_CERTIFICATE_PASSWORD` | The password you chose for the `.p12` export |
| Secret | `APPLE_API_KEY_P8` | The full text of the `.p8` file |
| Variable | `APPLE_API_KEY_ID` | Key ID |
| Variable | `APPLE_API_ISSUER_ID` | Issuer ID |
| Variable | `APPLE_TEAM_ID` | The 10-character Team ID |

These commands send the files to GitHub without printing them. The password command asks for its value.

```sh
base64 -i DeveloperID.p12 | gh secret set MACOS_CERTIFICATE_P12 --repo blastoinc/blasto --env blasto-mac-signing
gh secret set MACOS_CERTIFICATE_PASSWORD --repo blastoinc/blasto --env blasto-mac-signing
gh secret set APPLE_API_KEY_P8 --repo blastoinc/blasto --env blasto-mac-signing < AuthKey_YOUR_KEY_ID.p8
```

Use only those secret and variable names. The jobs do not read `APPLE_CERTIFICATE_P12` or `APPLE_CERTIFICATE_PASSWORD`.

Keep both files in an encrypted backup and delete the working copies.

## Set up Linux signing

Use GnuPG 2.2 or newer on a trusted computer. Create a main key that stays with you and a separate signing key for GitHub. If the GitHub copy leaks, you can revoke it and keep the main key.

1. Create the main key. Replace the name and email address, and choose a strong passphrase when asked.

```sh
gpg --quick-generate-key 'Blasto Releases <YOUR_PROJECT_EMAIL>' rsa4096 cert 5y
gpg --list-keys --with-colons 'YOUR_PROJECT_EMAIL' | awk -F: '$1 == "fpr" {print $10; exit}'
```

2. The second command prints the 40-character fingerprint. Use it here to add a signing key that lasts one year.

```sh
fingerprint=PASTE_THE_FINGERPRINT
gpg --quick-add-key "$fingerprint" rsa4096 sign 1y
```

3. Back up the main key and its revocation certificate offline. GnuPG saves the certificate in `~/.gnupg/openpgp-revocs.d/`.

```sh
gpg --armor --export-secret-keys "$fingerprint" > blasto-main-key-backup.asc
```

4. Send only the signing key to GitHub. The passphrase command asks for its value.

```sh
gpg --armor --export-secret-subkeys "$fingerprint" | gh secret set LINUX_GPG_PRIVATE_KEY --repo blastoinc/blasto --env blasto-linux-signing
gh secret set LINUX_GPG_PASSPHRASE --repo blastoinc/blasto --env blasto-linux-signing
gh variable set LINUX_GPG_FINGERPRINT --repo blastoinc/blasto --env blasto-linux-signing --body "$fingerprint"
```

| Kind | Name | Value |
| --- | --- | --- |
| Secret | `LINUX_GPG_PRIVATE_KEY` | The exported signing key, including its `BEGIN` and `END` lines |
| Secret | `LINUX_GPG_PASSPHRASE` | The passphrase for the key |
| Variable | `LINUX_GPG_FINGERPRINT` | The full fingerprint of the **main** key |

**Publish the fingerprint before the first signed release.** Add it to this page through a pull request and to blasto.dev. A key downloaded next to a file cannot prove who made it. People need the fingerprint from somewhere else to compare.

Before the signing key expires, add a new one with step 2 and repeat step 4. The main fingerprint stays the same.

## Set up Windows signing

Blasto uses **Azure Artifact Signing**. Azure keeps the private key, and GitHub signs in with a short-lived token. You never store a certificate file or an Azure password in GitHub.

1. [Create the Artifact Signing account and verify your identity](../packaging/windows/SIGNING.md#set-up-azure-artifact-signing). Create a **Public Trust** certificate profile.
2. [Connect the profile to GitHub](../packaging/windows/SIGNING.md#connect-an-existing-public-trust-profile). This creates the Entra app, its federated credential and the **Artifact Signing Certificate Profile Signer** role.
3. Add these to `blasto-windows-signing`.

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `AZURE_CLIENT_ID` | Application (client) ID of the Entra app |
| Variable | `AZURE_TENANT_ID` | Directory (tenant) ID of the Entra app |
| Variable | `AZURE_SUBSCRIPTION_ID` | Subscription of the signing account |
| Variable | `AZURE_SIGNING_ENDPOINT` | Account URI, such as `https://eus.codesigning.azure.net` |
| Variable | `AZURE_SIGNING_ACCOUNT` | Name of the signing account |
| Variable | `AZURE_CERTIFICATE_PROFILE` | Name of the Public Trust profile |
| Secret | `AZURE_SIGNER_NAME` | Optional. Exact name on the certificate, without `CN=` |

Windows signing uses GitHub OIDC with `azure/login` and `azure/artifact-signing-action`. The file digest is SHA256. The timestamp comes from `http://timestamp.acs.microsoft.com` with a SHA256 timestamp digest. The job signs `blasto.exe` before the MSI. If `AZURE_SIGNER_NAME` is set, the publisher must match that name. If it is unset, the signed file must still show a non-empty publisher.

You can [test one Windows signature](../packaging/windows/SIGNING.md#test-one-signature-without-making-a-release) before trying all three platforms.

## How signed files reach users

**GitHub Releases is the main source.** Running Release Blasto with **sign** and **publish** on the `github` or `all` channel uploads these files. The version tag is created at the same time.

| File | For |
| --- | --- |
| `Blasto-<version>-x64.msi` | Windows installer, signed |
| `blasto-<version>-win32-x64.zip` | Windows without an installer. Contains the signed `blasto.exe`. |
| `blasto-<version>-darwin-arm64.tar.gz` | Mac. Contains the signed and notarized `blasto`. |
| `blasto-<version>-linux-x64.tar.gz` and `.asc` | Linux archive and its GPG signature |
| `blasto-<version>-linux-x64` and `.asc` | Linux compiler and its GPG signature |
| `SHA256SUMS` and `SHA256SUMS.asc` | Checksums for every package and their GPG signature |
| `blasto-release-key.asc` | Public GPG key |

Only Windows has an installer. Mac and Linux users extract the archive and put `blasto` on their PATH. The release workflow never replaces files in a published version, so signing an older version needs a new version number.

The other channels work differently.

| Channel | What users get |
| --- | --- |
| Website and README | Links to the files on GitHub Releases. Update them after the release is public. |
| WinGet | The same signed MSI from GitHub Releases, after [Microsoft reviews the submission](../packaging/windows/WINGET.md). |
| npm | One package with all three compilers. A published npm release uses the signed Mac and Windows compilers. npm adds its own [provenance](../packaging/npm/README.md#configure-trusted-publishing). |
| Homebrew and Cargo | Source code built on the user's computer. These signatures do not apply. |
| Docker | An image built separately on Linux. These signatures do not apply. |

Pushing a version tag fails closed. The run names the required signing settings and does not create an unsigned draft. Use Release Blasto on `main` for signed files.

## Check a download

**Mac.** After extracting the archive, run this command while online. It succeeds only if Apple notarized the file.

```sh
codesign --verify --deep --strict --check-notarization -R='notarized' --verbose=2 blasto
```

Apple can't attach its approval to a standalone program, so a Mac may need a connection the first time it checks the file.

**Linux.** Import the key and compare its fingerprint with the one published on this page. Then check the archive, the compiler and the checksums.

```sh
gpg --import blasto-release-key.asc
gpg --fingerprint
gpg --verify blasto-<version>-linux-x64.tar.gz.asc blasto-<version>-linux-x64.tar.gz
gpg --verify blasto-<version>-linux-x64.asc blasto-<version>-linux-x64
gpg --verify SHA256SUMS.asc SHA256SUMS
sha256sum --check --ignore-missing SHA256SUMS
```

Look for `Good signature`. GPG also warns that the key is not certified until you mark it as trusted.

**Windows.** Run this in PowerShell. `Status` should be `Valid`, a timestamp certificate should be present, and the publisher name should be non-empty. If you know the expected publisher, it should match that name.

```powershell
Get-AuthenticodeSignature .\Blasto-<version>-x64.msi | Format-List Status, SignerCertificate, TimeStamperCertificate
Get-AuthenticodeSignature .\blasto.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
```

## When a signed build fails

- **Settings are missing.** Add the names in the error to that platform's environment. Check that you saved them there and not in another environment. Release tags and release builds stop here. Pull request and CI checks stay unsigned.
- **A version tag was pushed.** Use Release Blasto on `main` with **sign**. Tag pushes do not create unsigned drafts.
- **Only the owner can sign packages.** Start a new run on `main` as `blasto333`.
- **Expected one valid Developer ID Application certificate.** Check the Team ID and expiry date. Export the certificate together with its private key.
- **Apple rejected the compiler.** Read the notarization log in the job. For a login error, check the key ID, the issuer ID and that you made a team key.
- **The private key does not match `LINUX_GPG_FINGERPRINT`.** Use the fingerprint of the main key, not the signing key.
- **Azure login or signing fails.** Follow the [Azure troubleshooting steps](../packaging/windows/SIGNING.md#test-one-signature-without-making-a-release).

The jobs run [the signing scripts](../packaging/signing/). The Linux build tests them with a temporary key and no real credentials.
