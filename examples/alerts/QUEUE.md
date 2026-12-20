# Check one queued crash

Suppose the seat counter stopped when a room filled up. A [Blasto alert](README.md) can flag the problem. A test in your own copy of the program must reproduce it before a model gets involved.

Run the [queue script](repair-queue.py) on Linux or macOS with Python 3.11+ and Blasto 0.5.0. Keep the repair job on a trusted computer outside production and CI. Use the same private queue as `blasto alerts`. Give the receiver no GitHub or model credentials.

## Preview first

Start at the root of your trusted clone on `main`. Use a personal GitHub repository you own. Keep a trusted copy of the script and the compiled Blasto executable in `$HOME/bin`. Pick your own service, handler, deployed commit, repository, source file and extra tests. The example revision is fictional.

```sh
python3 -I "$HOME/bin/repair-queue.py" \
  --queue "$HOME/incidents/room" --service demo --handler seats \
  --revision 0123456789abcdef0123456789abcdef01234567 \
  --repo OWNER/REPO --file src/room.blasto \
  --hidden-tests "$HOME/checks/seats.tests" --blasto "$HOME/bin/blasto"
```

Expect `No matching panic.` or a preview message. This reads local files and Git metadata. It makes no network request, spends no budget and leaves the incident available.

## Allow one attempt

[Set up GitHub and a model](../../docs/language/connect.md). Check your GitHub login, configured model, provider charges, tests and permissions first. Use the same command with **both** `--run --budget 1` appended only when you authorize one attempt. The model may receive the selected calculation, signature and one public failing example. Keep sensitive data out of them.

The job runs `blasto fix src/room.blasto --configured --hidden-tests … --function seats --auto-pr OWNER/REPO`. Before calling a model, Blasto requires one reproducible arithmetic crash in a direct test of that helper, checks repository ownership and verifies the exact commit. The alert has no failing inputs, so confirm that the test matches the real problem. A change must pass all original and extra tests on native and WebAssembly builds. Check the repository for a draft. No automatic approval, merge, signing or deployment follows.

You can schedule that fixed command locally for a preapproved mapping. Disable it to stop processing. Pin the deployed revision in the command and the receiver. Never fill arguments from logs or use the latest checkout as the deployed revision.

## What the limit covers

- Each invocation reads one exact `panic` file. Other events stay available for review. The file must be at most 15 minutes old by local modification time. This measures receipt time. Sender clocks and upstream delays are outside this check.
- The queue must be outside Git, owned by your account and mode `0700`. Each incident must be mode `0600` with the exact normalized line and SHA-256 filename. The hash identifies the file. Protect the queue and the receiver’s authorization token separately.
- Use ordinary files without symlinks, a committed source up to 256 KiB and separate tests up to 16 KiB. The script reads a bounded record and discards child output. It stops the job after five minutes.
- A permanent `.claimed` file reserves the incident before starting Blasto. A second worker, failed request or timeout cannot spend that slot again. Preserve the receipt and claim. Blasto also limits automatic attempts per repository and commit in your local account. Use one repair machine. Review failures manually before considering further work.

Run `python3 -I test-queue.py` from this folder for offline checks with simulated Git and Blasto commands.
