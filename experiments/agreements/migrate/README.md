# Bring one part of an existing app to Blasto

Try the ticket calculator. Three $5 tickets cost $15. The experiment can recover that calculation from a PHP function or from two examples you confirmed on screen. You get a local web form, a command-line app, WebAssembly, a Worker and a list of questions. A whole app will usually have many rules we cannot see on screen.

## Run the example

Follow the [build instructions](../README.md#build-from-source) first. Use Node 24 and a new private folder outside the checkout for each result. From the repository root, run

```sh
m=experiments/agreements/migrate
work=$(mktemp -d)
node "$m/convert.mjs" "$work/tickets" --source "$m/examples/total.php" --observed "$m/examples/total.json" --verify
"$work/tickets/preview/app" 5 3
npx --yes wrangler@4.176.0 dev --local --config "$work/tickets/preview/wrangler.jsonc"
```

The program prints `15`. Open [the local form](http://127.0.0.1:8857/), enter `7` and `4` and press **Calculate**. Expect `28`. The browser calls a Worker running your compiled calculation. Stop Wrangler with Ctrl+C. The page is a fresh, simple form. It does not copy the original design.

Open `app.blasto` and `review.json` to see the generated tests, checked signatures and any questions. `--verify` runs this draft locally. Omit it when you want to inspect the source first. Use reviewed inputs in a trusted checkout. Keep all source, recordings, outputs, logs and credentials private. This tool makes no model calls. The tools may need internet access during installation.

## If you have the source

Start with a local, stationary copy of an application you may inspect. Scan the included examples first.

```sh
node "$m/inventory.mjs" "$m/examples" "$work/scan"
node "$m/convert.mjs" "$work/source" --source "$m/examples/total.php"
```

The scan saves numbered Blasto files and `inventory.json`. **Checked** means the compiler accepted a translation of that file. **Manual** means a translation was unavailable. **Skipped** covers limits and nonregular files. Check `stopped` for an incomplete scan. Hidden entries, symlinks, `vendor` and `node_modules` are excluded. Allow up to 4,096 entries, 128 PHP files, 16 directory levels, 256 KiB per file, 8 MiB total and about a minute of scanning.

The second command exits 3 with the source and a request for examples. It uses the [existing Tree-sitter PHP importer](../../../docs/language/migration.md). It never runs PHP, installs app dependencies or follows includes. Supported functions become separate, checked .blasto source per file. Controllers, database operations, authentication and unsupported libraries still need a developer. Use `blasto import php FILE --list` to inspect a mixed file.

For the web form, match the exact name and argument order of one pure integer function. Its implementation keeps signed 64-bit parameters. The form takes 1–4 unsigned 32-bit numbers and checks the return value fits the same range. A disagreeing example stops verification. The converter keeps both the test and the original rule.

## If you only have a screenshot, video or test account

1. Use a sandbox and synthetic data. Only inspect software you have permission to use. If you can open the app, use it yourself and record its inputs and answers. Skip the media step.
2. For media, use a short redacted recording or screenshot. On Linux the optional capture step needs `/usr/bin/prlimit`, FFmpeg 7 with the `fd` protocol and optionally English Tesseract. For example, replace `checkout.mp4` with your file and run
   ```sh
   node "$m/capture.mjs" checkout.mp4 "$work/frames"
   node "$m/observe.mjs" "$work/seen" --evidence "$work/frames/evidence.json"
   ```
   Inspect the frames locally. Capture accepts PNG, JPEG, MP4 or WebM up to 32 MiB and nine megapixels. It saves up to 12 stills at least five seconds apart in the first minute. Brief screens can be missed. `--no-ocr` skips text extraction. For simple rows like **Price 5**, **Quantity 3** and **Total 15**, the guide can suggest numbers. Check each one against the picture. Press Enter to decline a guess. The guide saves only confirmed values and a label. No file paths or text from the screen are executed.
   Suggestions need a tightly cropped form with only those label and number pairs. Field names must match. Results may be labeled Total, Result or Output. Extra rows, decimal points and currency symbols require manual entry. Use whole cents consistently if the original shows money.
3. For a walkthrough without recording, use `node "$m/observe.mjs" "$work/seen"` instead. Accept the default function and field names. Enter `5,3`, `15` and `Cart`. Record another case with `2,4`, `8` and `Cart`. List any questions or press Enter to finish.
4. After checking your observations, run `node "$m/convert.mjs" "$work/draft" --observed "$work/seen/observations.json" --verify`. You can also use the [saved observations](examples/total.json) directly.

## How it decides when to ask

To replay the full recording example, run `node "$m/tests/video.mjs"`. This optional test also needs FFmpeg with drawtext, the DejaVu Sans font and English Tesseract. It generates two known screens in a temporary directory, supplies the expected confirmations and checks a third calculation. Real recordings always require your own review.

Seeing `2,2 → 4` leaves addition and multiplication tied. The report asks you to try `1,1` because the two rules predict `2` and `1`. With no source, we require two distinct examples, one matching expression and no open questions. The bounded search tries up to 3,240 formulas using addition, subtraction, multiplication, minimum and maximum. It reports up to 16 matches. For one field it tries the value, double and square. With multiple fields it uses each once. Some different expressions are equivalent. A missing probe is inconclusive.

With PHP source, the function wins over any guess. The converter turns observations into tests. It withholds the preview if questions remain, two different examples are missing or a test fails. Exit 3 means more evidence or review is needed. Exit 1 means an input or verification failed. A successful `--verify` replays each observed answer on Linux, WASI and the compiled Worker module. The private preview includes sample values in its tests. Only `preview/public` is a static asset directory.

**A match only covers the examples.** Check an unseen input and the boundaries, then separately confirm refunds, taxes, roles, data storage and anything that moves money. Reviewers own those decisions. This experiment cannot log into an app, reconstruct hidden business logic or authorize a deployment.
