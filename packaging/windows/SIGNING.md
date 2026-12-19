# Sign a Blasto Windows release

The manual [Windows signing workflow](../../.github/workflows/windows-sign.yml) prepares release candidates. It can run an unsigned rehearsal without Azure. Signing, publication and WinGet submission each require a separate decision.

**Signed files expose the publisher's certificate details**, including the individual's name and location. Uploading a workflow artifact to this public repository can make that information public before a release. Review the certificate subject and accept that disclosure before approving signing. Keep identity records out of GitHub.

## Set up Azure Artifact Signing

An independent maintainer can sign under their own verified name. If the portal asks for formation documents, check which identity you selected. The organization and individual requests are separate. Check for an existing individual request before starting another. Keep identity documents private. A project contact page cannot replace the legal records Microsoft requests for an organization.

1. Check [individual eligibility and billing](https://learn.microsoft.com/azure/artifact-signing/quickstart). Public Trust for individuals requires US or Canadian residency and an Azure subscription billed to an **Individual** account. Confirm the legal name and sold-to address match the government ID before applying. Review service charges.
2. Register `Microsoft.CodeSigning` and create an Artifact Signing account in a supported Azure region. The setup operator needs permission to create the resources and assign roles. Grant the person completing verification subscription Reader access and **Artifact Signing Identity Verifier** on the account.
3. In **Identity validations**, switch to **Individual** and select **New identity → Public**. Choose the subscription's billing account, review the read-only details and preview the certificate subject. Use an email address accessible with the matching Microsoft account.
4. When the request shows **Action Required**, open the verification link personally. Complete the provider's mobile ID check and share the Verified ID through Microsoft Authenticator. Wait for **Completed** in Azure before creating a **Public Trust** certificate profile for release signing.
5. Create a dedicated Microsoft Entra app registration and service principal. Grant that principal only [Artifact Signing Certificate Profile Signer](https://learn.microsoft.com/azure/artifact-signing/tutorial-assign-roles) at this certificate profile's scope. Use the service principal object ID for role assignment and the app's client ID for login.

## Protect GitHub access

A repository administrator must configure **Settings → Environments → New environment** manually before enabling signing. Create `blasto-windows-signing`, enable **Required reviewers** with `blasto333`, and restrict deployment to the selected **branch** `main` only. Exclude tags and disable administrator bypass. If the sole reviewer initiates the run, leave **Prevent self-review** unchecked.

In the Entra app, add a federated credential using **Other issuer** with the exact values below. The [immutable subject](https://docs.github.com/actions/reference/security/oidc#immutable-subject-claims) includes both numeric IDs. The environment supplies the subject suffix, so GitHub enforces the branch restriction.

| Field | Value |
| --- | --- |
| Issuer | `https://token.actions.githubusercontent.com` |
| Subject | `repo:blasto333@2765230/blasto@1502668050:environment:blasto-windows-signing` |
| Audience | `api://AzureADTokenExchange` |

Add these settings **inside that GitHub environment**. OIDC login requires no client secret or private key.

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `AZURE_CLIENT_ID` | App registration's application ID |
| Variable | `AZURE_TENANT_ID` | Entra directory ID |
| Variable | `AZURE_SUBSCRIPTION_ID` | Subscription hosting the signing account |
| Variable | `AZURE_SIGNING_ENDPOINT` | Regional HTTPS endpoint from the Artifact Signing account |
| Variable | `AZURE_SIGNING_ACCOUNT` | Artifact Signing account name |
| Variable | `AZURE_CERTIFICATE_PROFILE` | Release certificate profile name |
| Secret | `AZURE_SIGNER_NAME` | Exact case-sensitive certificate subject simple name, without the `CN=` prefix |

## Coordinated release

Choose `github` or `all` in [Release Blasto](../release/README.md). The coordinated path builds the selected main commit, then awaits the configured signing approval on a publish run. Approving that job permits the workflow to publish the resulting signed downloads and create the tag. With `all`, the WinGet submission can proceed after verification. Review the configuration, source revision and certificate disclosure first.

## Rehearse, approve and stage a standalone signing run

1. In **Actions → Prepare Blasto for Windows signing**, run from `main` with the numeric version (for example, `0.2.0`) and signing unchecked. The matching tag must point to a commit in the history of `main`. The Cargo files, license, source, examples and WiX definition must match `main`. Review the tag commit, build, test and installer results. A rehearsal exercises packaging without testing Azure access or signatures.
2. Run again with signing checked. Review the workflow revision, tag commit, compiler SHA-256, publisher settings and disclosure before approving the pending deployment. The workflow requests signatures and timestamps for the EXE and then the MSI. It checks the expected publisher, embedded compiler and installer behavior, then computes package hashes.
3. Download `signed-windows-<version>` from the successful run. Review both signatures and timestamps on Windows. Check the Windows ZIP and MSI against `dist/downloads/SHA256SUMS`. Stage those files in the matching **draft** release and replace any unsigned Windows candidates there.
4. Merge the two Windows checksum entries into the draft's `SHA256SUMS`, replacing prior entries by filename. Preserve other platforms, remove duplicates and verify every final asset. Never silently replace a published artifact.
5. Obtain release approval before publishing the draft. After publication, validate and test the generated `target/windows/winget/<version>/` manifests using the [WinGet checklist](README.md#test-and-submit) before a separate submission. The signing workflow only uploads workflow artifacts.
