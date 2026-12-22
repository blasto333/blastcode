# Blasto handoff for the Grok bot

[Read the setup guide](HANDOFF.md) · [Copy the bot prompt](BOT-PROMPT.md) · [Download the complete ZIP](https://raw.githubusercontent.com/blasto333/blasto/codex/coord-grok-handoff/tools/grok-vm/Blasto-VM-Paced.zip)

The ZIP contains the same prompt, guide, Python tools and offline tests as this folder. Use a fresh private directory on a Linux VM. Keep your current queue and results intact. The manager can plan 100 tasks and run up to six at a time. It starts paused.

### Send this to Grok

> Read https://github.com/blasto333/blasto/blob/codex/coord-grok-handoff/tools/grok-vm/BOT-PROMPT.md and follow the setup guide for a readiness check only. Get the ZIP and checksum from https://github.com/blasto333/blasto/tree/codex/coord-grok-handoff/tools/grok-vm and verify them first. Preserve any existing manager and queue. Check Codex sign-in privately. If needed, ask me to run `codex login --device-auth` in the VM terminal, wait for **done**, and verify ChatGPT sign-in again. Never ask for my code or API key. Report the checks and blockers privately. Stop before starting any live jobs.

### Verify the archive

Download only from this repository. Verify the ZIP before extracting it and check the files inside before running any Python. Use a new, empty directory for this step.

```sh
set -eu
umask 077
curl -fLsS --proto '=https' --proto-redir '=https' -o Blasto-VM-Paced.zip https://raw.githubusercontent.com/blasto333/blasto/codex/coord-grok-handoff/tools/grok-vm/Blasto-VM-Paced.zip
printf '%s  %s\n' 'f4fdc25f2304a4f1218c5c92dd0cad9fe134fab955132cbcac872f64bf6186ae' 'Blasto-VM-Paced.zip' | sha256sum -c -
python3 -I -m zipfile -e Blasto-VM-Paced.zip .
cd Blasto-VM-Paced
sha256sum -c SHA256SUMS
```

Read the [full handoff](HANDOFF.md) before setup. The manager estimates Codex usage from the signed-in account on the VM. It cannot guarantee exact consumption or enforce billing limits. Keep live jobs paused until the owner confirms the spending controls and approves a pilot against the reviewed main commit.
