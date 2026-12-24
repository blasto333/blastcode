# Azure

**Source preview.** Your café keeps today's menu in Azure Blob Storage, a service that stores files online. This program saves the menu there and reads it back. The same module can also send a message to a queue and read a secret.

These functions are not in a published release yet. [Build Blasto from source](https://github.com/blastoinc/blasto#install-from-source) and use `target/release/blasto`.

## Save a menu

You need an Azure storage account with a container. A container is a named place for files. [Create one](https://learn.microsoft.com/en-us/azure/storage/blobs/storage-quickstart-blobs-portal) first, then use its name instead of `cafe-menu`. Azure may charge for storage and requests.

Save this program as `menu.blasto`.

```text
import { blobGet, blobPut } from "blasto:azure";

function main(): void {
    blobPut("cafe-menu", "today.txt", "Tea 3, Cake 5");
    console.log(blobGet("cafe-menu", "today.txt"));
}
```

Build it. Then give it the name of your storage account and run it. The program also needs [your Azure sign-in](#sign-in-without-a-key-in-the-code).

```sh
target/release/blasto build menu.blasto -o menu
export AZURE_STORAGE_ACCOUNT='cafemenu'
./menu
```

It prints the menu.

```text
Tea 3, Cake 5
```

The first build downloads Rust packages and can take several minutes. No AI is involved.

## Sign in without a key in the code

Blasto never accepts an Azure key in a `.blasto` file. There is no option for one. The program looks for your sign-in when it runs. It uses the first match in this list.

1. **A client secret.** Set `AZURE_TENANT_ID`, `AZURE_CLIENT_ID` and `AZURE_CLIENT_SECRET`. These belong to an app you registered in Azure.
2. **A workload identity.** Azure Kubernetes Service sets `AZURE_FEDERATED_TOKEN_FILE` and the other variables for you.
3. **A managed identity.** Azure App Service, Functions and Container Apps set `IDENTITY_ENDPOINT` for you. On an Azure virtual machine, set `AZURE_TOKEN_CREDENTIALS` to `ManagedIdentityCredential`. To choose an identity you created yourself, set `AZURE_CLIENT_ID` too.
4. **Your own computer.** Run `az login` with the [Azure command line tool](https://learn.microsoft.com/en-us/cli/azure/authenticate-azure-cli) first. The Azure Developer CLI works too.

Use a managed identity when the program runs on Azure, because it has no secret to look after. Account keys, connection strings and SAS links do not work here.

Signing in is not enough by itself. The identity also needs a role for each service. Owning the storage account does not include reading its files.

| To use | Give the identity this role |
| --- | --- |
| `blobGet`, `blobPut` and `blobDelete` | [Storage Blob Data Contributor](https://learn.microsoft.com/en-us/azure/storage/blobs/assign-azure-role-data-access) |
| `queueSend` | [Storage Queue Data Message Sender](https://learn.microsoft.com/en-us/azure/storage/queues/assign-azure-role-data-access) |
| `getSecret` | [Key Vault Secrets User](https://learn.microsoft.com/en-us/azure/key-vault/general/rbac-guide) |

A new role can take a few minutes to work.

To read the account name from another variable, give the name of that variable.

```text
blobGet("cafe-menu", "today.txt", { accountEnv: "CAFE_ACCOUNT" })
```

The compiler rejects anything that does not look like a variable name and does not repeat it in the error. This check cannot spot every secret, so review your code before you share it.

To try a native program against a server on this computer, set `AZURE_STORAGE_BLOB_URL` or `AZURE_STORAGE_QUEUE_URL` to a local address such as `http://127.0.0.1:8080`. Those local storage calls skip credentials, because the Azure SDK requires HTTPS when credentials are present. `AZURE_KEYVAULT_URL` can hold the same kind of address. A local vault call sends `Authorization: Bearer local-token`. Any other local HTTP vault is refused. Production still uses the usual Azure HTTPS addresses.

## Plan for a failure

A call by itself stops the program when it fails. Add a backup after `??` or read the reason in an `else` block.

```text
if (const menu = blobGet("cafe-menu", "today.txt")) {
    console.log(menu);
} else (const reason) {
    console.log(reason);
}
```

If there is no such file, the reason is `no blob has this name in this container`.

`blasto test` never opens a connection. Every call fails with `the network is off in tests`, so you can test your backup.

## Send a message to a queue

A queue holds messages until another program picks them up. `queueSend` puts one in Azure Queue Storage and returns the ID that Azure gave it.

```text
const id = queueSend("orders", "One tea");
```

The queue must already exist in the same storage account. Azure can deliver a message more than once. Write the program that reads it so a repeat does no harm.

Blasto sends your text as it is. An Azure Functions queue trigger expects Base64 text unless you change it. Set `messageEncoding` to `none` in its `host.json` file.

## Read a secret

Key Vault keeps passwords and keys for your programs. `getSecret` returns the current value as text. Tell the program where your vault is.

```sh
export AZURE_KEYVAULT_URL='https://cafe.vault.azure.net'
```

Then give the name of the secret.

```text
const password = getSecret("database-password");
```

To read the address from another variable, add `{ vaultUrlEnv: "CAFE_VAULT" }`. Do not print the secret or put it in a web page.

## Where it runs

Use this module in a native program or a native server. It does not run on Cloudflare Workers. The Azure SDK for Rust opens its own secure connections, and a Blasto program in a Worker cannot do that. The compiler stops before it builds anything.

```text
`blasto:azure` does not support Cloudflare Workers. Use a native program or a native server
```

Blasto does not replace the SDK with code of its own. For a Worker, put the Azure call in a small native server and call that server with [`blasto:http`](http.md#use-it-in-a-cloudflare-worker). Check who is asking before the server answers. To keep files next to a Worker, use R2 with [`blasto:cloudflare`](cloudflare.md).

Browser, CGI, assembly and non-desktop `--target` builds do not support these calls either. See [where modules work](stdlib.md#where-modules-work).

## Function reference

| Function | Result |
| --- | --- |
| `blobGet(container, blob)` | The text of the file. It fails if there is none. |
| `blobPut(container, blob, body)` | `OK`. It replaces an older file with the same name. |
| `blobDelete(container, blob)` | `OK`. It fails if there is no such file. |
| `queueSend(queue, message)` | The ID of the message. |
| `getSecret(secretName)` | The current value of the secret. |

Every input is a string. Every function returns a `string` and accepts options in braces at the end. In Azure, a blob is a file inside a container.

| Option | Default | Use |
| --- | --- | --- |
| `accountEnv` | `"AZURE_STORAGE_ACCOUNT"` | The variable with the name of the storage account. For blobs and queues only. |
| `vaultUrlEnv` | `"AZURE_KEYVAULT_URL"` | The variable with the address of the vault. For `getSecret` only. |

## Limits

- A file holds UTF-8 text up to 1 MiB. `blobPut` marks it as plain text.
- A queue message holds up to 64 KiB. It cannot be empty or contain control characters, apart from tabs and new lines.
- Blobs and queues work in the public Azure cloud only. `getSecret` also accepts vault addresses from Azure China and Azure Government. For a client secret there, set `AZURE_AUTHORITY_HOST` to the sign-in address of that cloud.
- `blasto:aws` and `blasto:gcp` also have a `getSecret`. Import each one in its own file.
- A call stops after 30 seconds in a native program and after 4 seconds in a native server. Finding your sign-in counts too.
- The Azure SDK can try again after a short network problem. A call that ran out of time may still have changed something.

| Reason | What to check |
| --- | --- |
| `missing environment variable AZURE_STORAGE_ACCOUNT` | The variable is set where the program runs. |
| `environment variable NAME must hold the name of a storage account` | Use only the name, such as `cafemenu`, without `https://`. |
| `environment variable NAME must hold an address such as https://cafe.vault.azure.net` | The address of the vault, with nothing after it. |
| `could not load the Azure credentials. Check the AZURE_ variables` | Every variable for your sign-in is set. |
| `could not sign in to Azure. Check the Azure credentials` | Run `az login` again, or check that the client secret has not expired. |
| `Azure refused the credentials` | The storage account or vault belongs to the same Azure tenant as your sign-in. |
| `this Azure identity may not do that` | The role of the identity, and the network rules of the account or vault. |
| `no container has this name in this account` | Create the container first. |
| `could not connect to Azure` | The network, and the spelling of the account name. |
| `Azure took too long to answer` | The network. The program may also be waiting for a sign-in that is not there. |

Reasons never include the name of a file, a message, a secret or a credential.
