# Sign a Blasto Windows release

The manual [Windows signing workflow](../../.github/workflows/windows-sign.yml) prepares release candidates. Pull request and CI checks can stay unsigned. A Windows release build must sign. Signing, publication and WinGet submission each require a separate decision.

To sign Mac, Linux and Windows together, select **sign** in the [release signing guide](../../docs/CODE_SIGNING.md). Release builds for `github`, `npm`, `all` and `windows` require that option. It calls this same workflow and uses the Azure settings below.

**Signed files expose the publisher's certificate details**, including the individual's name and location. Uploading a workflow artifact to this public repository can make that information public before a release. Review the certificate subject and accept that disclosure before approving signing. Keep identity records out of GitHub.

## Connect an existing Public Trust profile

**Already verified? Start here.** In [Azure](https://portal.azure.com/), open **Artifact Signing Accounts → your account → Certificate profiles**. Look for an **Active** profile of type **Public Trust**. If only the identity is complete, create a Public Trust certificate profile from that identity. Keep using the individual Blasto identity. Skip the initial verification steps below.

1. Protect the [GitHub signing environment](https://github.com/blastoinc/blasto/settings/environments) using [the settings below](#protect-github-access) before granting Azure access.
2. Open **Microsoft Entra ID → App registrations**. Select your dedicated Blasto app. If needed, select **New registration**, enter `Blasto Windows signing`, choose **Single tenant**, leave the redirect URI empty and select **Register**. Keep the app separate from other products.
3. In that app, open **Certificates & secrets → Federated credentials → Add credential → Other issuer**. Copy the issuer, subject and audience from [Protect GitHub access](#protect-github-access). Name the credential `blasto-main-signing`. OIDC lets GitHub request short-lived access during an approved job.
4. In the Azure signing account, select the **certificate profile**. In **Access control (IAM) → Add role assignment**, select **Artifact Signing Certificate Profile Signer**. Choose **User, group, or service principal** and select the Blasto app. Review the [profile scope](https://learn.microsoft.com/azure/artifact-signing/tutorial-assign-roles) before assigning. Grant signing access only to the selected profile.
5. Fill in the six variables under **GitHub → Settings → Environments → blasto-windows-signing**. `AZURE_SIGNER_NAME` is optional. Never share a private key, PFX or identity document. Keep [the example test action](../../docs/GITHUB_ACTIONS.md) separate from signing.

### Find the account and endpoint

On the signing account’s **Overview** page, copy the account name from the page title, the **Subscription ID** and the **Account URI**. The endpoint depends on the signing account’s [Azure region](https://learn.microsoft.com/azure/artifact-signing/how-to-signing-integrations). For example, East US uses `https://eus.codesigning.azure.net`.

If the portal hides a field, open **Azure Cloud Shell → Bash** in the correct subscription. These two lookups only read account information. Azure CLI may offer to install the [Artifact Signing extension](https://learn.microsoft.com/cli/azure/artifact-signing).

```sh
az account show --query '{name:name,subscription:id,tenant:tenantId}' -o table
az artifact-signing list --query '[].{account:name,group:resourceGroup,region:location,endpoint:accountUri}' -o table
```

Pick the row for your project. To list active profiles, replace the two placeholders with the group and account from that row.

```sh
az artifact-signing certificate-profile list -g YOUR_GROUP --account-name YOUR_ACCOUNT --query "[?profileType=='PublicTrust' && status=='Active'].{profile:name,status:status}" -o table
```

## Set up Azure Artifact Signing

An independent maintainer can sign under their own verified name. If the portal asks for formation documents, check which identity you selected. The organization and individual requests are separate. Check for an existing individual request before starting another. Keep identity documents private. A project contact page cannot replace the legal records Microsoft requests for an organization.

1. Check [individual eligibility and billing](https://learn.microsoft.com/azure/artifact-signing/quickstart). Public Trust for individuals requires US or Canadian residency and an Azure subscription billed to an **Individual** account. Confirm the legal name and sold-to address match the government ID before applying. Review service charges.
2. Register `Microsoft.CodeSigning` and create an Artifact Signing account in a supported Azure region. The setup operator needs permission to create the resources and assign roles. Grant the person completing verification subscription Reader access and **Artifact Signing Identity Verifier** on the account.
3. In **Identity validations**, switch to **Individual** and select **New identity → Public**. Choose the subscription's billing account, review the read-only details and preview the certificate subject. Use an email address accessible with the matching Microsoft account.
4. When the request shows **Action Required**, open the verification link personally. Complete the provider's mobile ID check and share the Verified ID through Microsoft Authenticator. Wait for **Completed** in Azure before creating a **Public Trust** certificate profile for release signing.
5. Create a dedicated Microsoft Entra app registration and service principal. Grant that principal only [Artifact Signing Certificate Profile Signer](https://learn.microsoft.com/azure/artifact-signing/tutorial-assign-roles) at this certificate profile's scope. Use the service principal object ID for role assignment and the app's client ID for login.

## Protect GitHub access

Open **Settings → Environments** and choose `blasto-windows-signing`. Create it only if missing. Restrict deployment to the selected **branch** `main` only. Exclude tags. Keep this environment for Azure’s identity check. The current workflows check the owner for both dispatch and reruns. The model environment and PR review rules are separate.

**Check older runs before removing the prompt.** [GitHub reruns use the original commit](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/re-run-workflows-and-jobs). For 30 days after a run starts, older workflows could sign without the new owner check. Keep **Required reviewers** enabled until all such runs expire if anyone else can start or rerun Actions. Check collaborators, installed apps and delegated tokens. If only the owner controls Actions, clear **Required reviewers** and save after the owner checks land on `main`. Keep access owner-only during the transition. Restore the reviewer before granting anyone else write access or Actions control during this window.

In the Entra app, add a federated credential using **Other issuer** with the exact values below. The [immutable subject](https://docs.github.com/actions/reference/security/oidc#immutable-subject-claims) includes both numeric IDs. The environment supplies the subject suffix, so GitHub enforces the branch restriction.

| Field | Value |
| --- | --- |
| Issuer | `https://token.actions.githubusercontent.com` |
| Subject | `repo:blastoinc@372207722/blasto@1502668050:environment:blasto-windows-signing` |
| Audience | `api://AzureADTokenExchange` |

Add these settings **inside that GitHub environment**. OIDC login requires no client secret or private key.

| Kind | Name | Value |
| --- | --- | --- |
| Variable | `AZURE_CLIENT_ID` | Entra app Overview → Application (client) ID |
| Variable | `AZURE_TENANT_ID` | Entra app Overview → Directory (tenant) ID |
| Variable | `AZURE_SUBSCRIPTION_ID` | Signing account Overview → Subscription ID |
| Variable | `AZURE_SIGNING_ENDPOINT` | Signing account Overview → Account URI, HTTPS base address only |
| Variable | `AZURE_SIGNING_ACCOUNT` | Signing account Overview → account name at the top |
| Variable | `AZURE_CERTIFICATE_PROFILE` | Certificate profiles → active Public Trust profile → Name |
| Secret | `AZURE_SIGNER_NAME` | Optional. Exact case-sensitive certificate subject simple name, without the `CN=` prefix |

The signing job uses `azure/login` and `azure/artifact-signing-action` with a SHA256 file digest, an RFC3161 timestamp from `http://timestamp.acs.microsoft.com` and a SHA256 timestamp digest. It signs `blasto.exe` before the MSI. Every signed file is checked with `Get-AuthenticodeSignature`: `Status` must be `Valid`, a timestamp must be present, and the publisher must be verified. If `AZURE_SIGNER_NAME` is set, the publisher must match that name. If it is unset, the publisher must be non-empty.

### Move repository variables into the environment

If you saved the six variables at repository scope, the signing job can already see them. Move them to limit which jobs have access. This change grants no Azure permissions.

Sign in to the GitHub CLI as `blasto333` on your computer. With Python 3.9+ and the [migration helper](../../.github/Blasto-Move-Azure.py), run these commands from the checkout.

```sh
python3 .github/Blasto-Move-Azure.py
python3 .github/Blasto-Move-Azure.py --apply
```

The first command previews the six names. The second creates only missing environment variables, compares all six values and stops if two copies disagree. Type `DELETE` to remove the verified repository copies. The script checks both locations again before each deletion. Avoid editing the variables while it runs. If interrupted, preview again. Only the six named variables are eligible.

GitHub cannot read back a secret value. The helper leaves all secrets alone. If `AZURE_SIGNER_NAME` is a repository secret, re-enter the certificate's exact common name as a secret in `blasto-windows-signing`. Confirm the new secret works before removing the old one.

### When a standalone test passes but the release cannot find the publisher

The direct workflow can read repository secrets. A reusable workflow needs the caller to pass them explicitly. The coordinated release passes just the repository publisher name as `REPOSITORY_SIGNER_NAME` to the signing and WinGet workflows. The protected job uses `AZURE_SIGNER_NAME` first, then the caller's value if necessary. You never need to create the alias in Settings. No certificate or signing key is copied.

If you set `AZURE_SIGNER_NAME`, confirm the spelling and that you used **Environment secrets** in `blasto-windows-signing`. Keep the repository copy until the new setting works. After a workflow change, start a fresh run on the reviewed `main` commit. Re-running the old job uses the old workflow.

## Test one signature without making a release

Open [Prepare Blasto for Windows signing](https://github.com/blastoinc/blasto/actions/workflows/windows-sign.yml) and select **Run workflow** on `main`. Enter the numeric version from the current `Cargo.toml`. Check **Test current main**. For an unsigned rehearsal, leave **Sign with the individual Blasto profile** unchecked. For a real signature test, check both boxes.

Before starting, check the workflow commit, profile, expected name and any Azure signing costs. The job builds and tests the exact commit and records the unsigned EXE hash before signing. The real test signs and timestamps one Windows executable, verifies trust and the publisher, then removes the executable. Only the unsigned input is stored temporarily as a workflow artifact. GitHub job logs are public. The test does not sign an installer, upload signed files, create tags or publish releases.

If login reports `AADSTS70025`, Azure found the application but it has no federated credential. Open **App registrations → All applications** and select the app whose Application (client) ID matches `AZURE_CLIENT_ID`. Under **Manage → Certificates & secrets → Federated credentials**, select **Add credential → Other issuer**. Use the exact [issuer, subject and audience](#protect-github-access). Select **Add**. Allow time for the change to propagate before retrying the failed job.

For other login failures, compare the tenant, subscription, app ID and federated subject. If Azure denies signing, check the app’s role on the selected profile. If the publisher check fails and `AZURE_SIGNER_NAME` is set, compare it to the certificate’s common name. If that secret is unset, the signed file must still show a non-empty publisher.

### Azure reports “No subscriptions found”

The app must have access to the subscription that contains the signing profile. A successful login as the account owner does not grant the application access.

1. In **Artifact Signing Accounts → your account → Overview**, compare the **Subscription ID** with `AZURE_SUBSCRIPTION_ID` in the [signing environment](https://github.com/blastoinc/blasto/settings/environments). Note the **Resource group**.
2. In **Microsoft Entra ID → App registrations → All applications**, find the application by `AZURE_CLIENT_ID`. Compare its **Directory (tenant) ID** to `AZURE_TENANT_ID` and to the subscription's directory.
3. Open [Azure Cloud Shell](https://shell.azure.com/) in that directory and choose **Bash**. Run the following block to check the app and profile. Enter the four GitHub variable values and the Azure resource group at the prompts. Keep account details private.

```bash
(
  set -e
  read -rp "AZURE_SUBSCRIPTION_ID: " sub
  read -rp "AZURE_CLIENT_ID: " client
  read -rp "AZURE_SIGNING_ACCOUNT: " account
  read -rp "AZURE_CERTIFICATE_PROFILE: " profile
  read -rp "Resource group: " group
  az account set --subscription "$sub"
  az account show --query '{subscription:name,tenant:tenantId}' -o table
  sp=$(az ad sp show --id "$client" --query id -o tsv)
  scope="/subscriptions/$sub/resourceGroups/$group/providers/Microsoft.CodeSigning/codeSigningAccounts/$account/certificateProfiles/$profile"
  az resource show --ids "$scope" --query id -o tsv
  az ad sp show --id "$client" --query '{app:displayName,client:appId}' -o table
  az role assignment list --scope "$scope" --assignee "$sp" --include-inherited --query '[].roleDefinitionName' -o tsv
  read -rp "Correct app and profile, and missing signer role? Type yes to assign: " confirm
  [ "$confirm" = yes ] || exit 1
  az role assignment create --assignee-object-id "$sp" --assignee-principal-type ServicePrincipal \
    --role "Artifact Signing Certificate Profile Signer" --scope "$scope" -o table
)
```

Type `yes` only if the app and profile are correct and the signer role is missing. The [signer role](https://learn.microsoft.com/azure/artifact-signing/tutorial-assign-roles) applies to that profile alone. The operator needs permission to assign roles. If the role already exists, skip creation. Allow up to ten minutes for propagation. Retry the failed test job and review its deployment request. Never grant the app subscription Owner or Contributor to fix this error.

## Coordinated release

Choose `github` or `all` in [Release Blasto](../release/README.md). On a publish run the owner’s manual dispatch authorizes signing, publication of the resulting downloads and tag creation. With `all`, the WinGet submission can proceed after verification. Review the configuration, source revision and certificate disclosure first.

## Rehearse and stage a standalone signing run

1. In **Actions → Prepare Blasto for Windows signing**, run from `main` with the numeric version (for example, `0.2.0`) and signing unchecked. The matching tag must point to a commit in the history of `main`. The Cargo files, license, source, examples and WiX definition must match `main`. Review the tag commit, build, test and installer results. A rehearsal exercises packaging without testing Azure access or signatures.
2. Review the workflow revision, tag commit, compiler SHA-256, publisher settings and disclosure. Run again with signing checked. The workflow requests signatures and timestamps for the EXE and then the MSI. It checks the expected publisher, embedded compiler and installer behavior, then computes package hashes.
3. Download `signed-windows-<version>` from the successful run. Review both signatures and timestamps on Windows. Check the Windows ZIP and MSI against `dist/downloads/SHA256SUMS`. Stage those files in the matching **draft** release and replace any unsigned Windows candidates there.
4. Merge the two Windows checksum entries into the draft's `SHA256SUMS`, replacing prior entries by filename. Preserve other platforms, remove duplicates and verify every final asset. Never silently replace a published artifact.
5. Obtain release approval before publishing the draft. After publication, validate and test the generated `target/windows/winget/<version>/` manifests using the [WinGet checklist](README.md#test-and-submit) before a separate submission. The signing workflow only uploads workflow artifacts.
