# Ask a question with `blasto spec ask`

This page explains how to ask one question about an app from its BlastoSpec files, without calling a model.

## What the command does

`blasto spec ask` reads `.blastospec` files, or older `.json` files, and answers a question in plain words. You can name one file or a folder. The question can be the remaining words on the command line, or `--question`.

The command looks through the spec for matching rules, examples, routes, sign-in methods and other items. It then writes an answer that cites the files and items it used. A question that asks how many counts those distinct items. Sign-up questions treat register, SSO, password, Google, Apple and Microsoft as related words.

It works offline. It never calls a model and never needs an API key. If the specs do not mention the topic, it says so.

## A small example

The pottery class spec says five seats are left before anyone arrives.

```sh
blasto spec ask spec/room.blastospec How many seats are left before anyone signs up?
```

Expect an answer that points at `room.blastospec` and the start example. From a source checkout, build first and use `target/release/blasto`.

Add `--json` to see the matching items. Add `--language es` for Spanish. Spanish answers use formal usted.

## Limits

The answer uses only what the specs contain. It does not run the app or approve a rule. Specs can be up to 512 KiB together, the same limit as `blasto spec describe`. Review the answer against the files before you share it.
