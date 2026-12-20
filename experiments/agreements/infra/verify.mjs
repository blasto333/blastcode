// Run the compiled module in a child process. The parent bounds total time.
// Only compiler output and this project's fixed host code are executable.
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";

const root = process.argv[2];
const { promises, routes } = JSON.parse(readFileSync(0, "utf8"));
const load = file => import(pathToFileURL(join(root, file)));
const { handler } = await load("aws/index.mjs");
const { default: cloudflare } = await load("check/index.mjs");
const passed = [];
for (const { path, inputs, expected } of promises) {
  const route = routes.find(r => r.path === path);
  const query = new URLSearchParams(inputs).toString();
  const request = new Request("http://127.0.0.1" + path + (query ? "?" + query : ""));
  const response = await cloudflare.fetch(request);
  const result = await handler({
    version: "2.0", requestContext: { http: { method: "GET" } }, rawPath: path, rawQueryString: query,
  });
  const wanted = { [route.field]: expected };
  passed.push({
    cloudflare: response.status === 200 && isDeepStrictEqual(await response.json(), wanted),
    aws: result.statusCode === 200 && isDeepStrictEqual(JSON.parse(result.body), wanted),
  });
}
process.stdout.write(JSON.stringify(passed));
