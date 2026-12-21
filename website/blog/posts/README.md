# Add a Blasto Blog story

Tell one story that helps someone build or change software. Show the result, explain how to try it, then name one thing the example can't prove. Link public work readers can inspect. Label plans, previews and fictional stories clearly. Keep the [daily feed](../../updates.json) separate.

1. Check the [blog](https://blasto.dev/blog/), the files here and open pull requests. Count new stories once, by first publication in New York. Aim for one a week and a second if there’s another good story. Keep [the first feature](../the-last-table.json) at its original address.
2. Save a local draft outside the repo. Start with the three rows in [the offline test](../../test-posts.mjs). Replace all the invented details. Use a JSON list with an opening row and two to ten sections. Each row has a short `title`, a plain-text paragraph in `story` and a positive integer `pr`. Check that the corresponding public Blasto PR merged and backs the claim. Use no HTML or private material.
3. Use a fresh key in local D1. With a [source build and Wrangler 4](../../README.md#build-the-blog-from-local-d1), run these commands from the repository root. Replace the example slug, key and day. Review the export before committing it.

```sh
set -e
cli=target/release/blasto
"$cli" d1 migrate blasto-blog --local
"$cli" d1 push blasto-blog menu-v1 --local < ../draft.json
"$cli" d1 pull blasto-blog menu-v1 --local > ../review.json
cmp ../draft.json ../review.json
cp ../review.json website/blog/posts/2026-12-21-menu.json
node website/build-docs.mjs
node website/test-docs.mjs
```

Use UTF-8, LF endings, a final newline and at most 32 KiB. A filename like `2026-12-21-menu.json` creates `/blog/menu/`. Use one unique lowercase name of up to 70 letters, digits and single hyphens. Use the publication day, not a future date. The filename doesn't schedule a release. Save revisions under new D1 keys and keep the same filename.

The [index](../../blog.blasto) keeps the feature at the top and shows newer articles first below it. The [article template](../../post.blasto) links directly to each PR. Check both pages on a phone and a desktop. For a renamed or removed post, use a clean build. A stale directory or symlink in the blog output stops the build. After publication, check both URLs and their styles against that build. Production serves static pages with no database access.
