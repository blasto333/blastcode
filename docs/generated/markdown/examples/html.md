# html.blasto

```blasto
/// Show a drink name in HTML. The template escapes the text.
/// test(page("Tea & cake") === "<p>Tea &amp; cake</p>");
function page(name: string): string {
    return html.template("<p>{{ name }}</p>");
}

function main(): void {
    console.log(page("Tea & cake"));
}
```
