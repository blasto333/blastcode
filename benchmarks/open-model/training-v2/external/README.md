# Practice with programs from other languages

Try the same rule in Python, Rust and Blasto. When a year is divisible by 100, is it a leap year? Compare the examples below for 1900 and 2000. Blasto's [February exercise](../projects/short.json) prints the number of days in the month. The other tracks return true or false.

## Two practice programs with public answers

[exercism.json](exercism.json) contains our own Blasto solutions and short task descriptions. We adapted the inputs and answers from Exercism's [MIT-licensed specifications](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/LICENSE). Keep [the notice](EXERCISM-LICENSE) with this data. The programs passed all 22 cases on native Linux and WASI. Keep them separate from the default training export and from evaluation. A model may already know public questions.

| Practice | Original cases | Source credited by Exercism |
| --- | --- | --- |
| Turn multiples into words | [Raindrops, all 18 cases](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/exercises/raindrops/canonical-data.json) | [Variation on FizzBuzz](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/exercises/raindrops/metadata.toml) |
| Count the ones in a number | [Eliud’s Eggs, all 4 cases](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/exercises/eliuds-eggs/canonical-data.json) | [Christian Willner and Eric Willigers](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/exercises/eliuds-eggs/metadata.toml) |

Each input is one nonnegative integer printed in decimal. Convert each expected integer to decimal text and keep word answers exactly as written. Case order matches the pinned source. These are practice materials, with no external program downloads or code execution required to read them.

## One rule in seven languages

Exercism's [nine shared leap year cases](https://github.com/exercism/problem-specifications/blob/2d081737e4914003f1b4c83781652c4b3fa0e3f5/exercises/leap/canonical-data.json) give us a way to check behavior across languages. Each track has a working example and tests. Some tracks disable a few tests for learners. Read the full specification before using them.

| Track | Reference | Checks |
| --- | --- | --- |
| Python | [Solution](https://github.com/exercism/python/blob/6a37e9ad0a1b7ceeb2b54a5df28fe54c6fdc4be0/exercises/practice/leap/.meta/example.py) | [Tests](https://github.com/exercism/python/blob/6a37e9ad0a1b7ceeb2b54a5df28fe54c6fdc4be0/exercises/practice/leap/leap_test.py) |
| Rust | [Solution](https://github.com/exercism/rust/blob/6cdd0231a1370dbad4aa90720c28cd9ea68aee48/exercises/practice/leap/.meta/example.rs) | [Tests](https://github.com/exercism/rust/blob/6cdd0231a1370dbad4aa90720c28cd9ea68aee48/exercises/practice/leap/tests/leap.rs) |
| TypeScript | [Solution](https://github.com/exercism/typescript/blob/73ab2c1b210431092f5a45683a96e2d3fb3012d1/exercises/practice/leap/.meta/proof.ci.ts) | [Tests](https://github.com/exercism/typescript/blob/73ab2c1b210431092f5a45683a96e2d3fb3012d1/exercises/practice/leap/leap.test.ts) |
| PHP | [Solution](https://github.com/exercism/php/blob/c733250e704e262092df151b73c26d26d418db94/exercises/practice/leap/.meta/example.php) | [Tests](https://github.com/exercism/php/blob/c733250e704e262092df151b73c26d26d418db94/exercises/practice/leap/LeapTest.php) |
| Java | [Solution](https://github.com/exercism/java/blob/3ca16efef82c3b7dafded86356b977da6d23f5f1/exercises/practice/leap/.meta/src/reference/java/Leap.java) | [Tests](https://github.com/exercism/java/blob/3ca16efef82c3b7dafded86356b977da6d23f5f1/exercises/practice/leap/src/test/java/LeapTest.java) |
| C# | [Solution](https://github.com/exercism/csharp/blob/81f5789fb8ac6f7e1534fad1a4f63b0d52d8b85b/exercises/practice/leap/.meta/Example.cs) | [Tests](https://github.com/exercism/csharp/blob/81f5789fb8ac6f7e1534fad1a4f63b0d52d8b85b/exercises/practice/leap/LeapTests.cs) |
| JavaScript | [Solution](https://github.com/exercism/javascript/blob/ed04d5958be1d57da167bd978e271ed5895e89d5/exercises/practice/leap/.meta/proof.ci.js) | [Tests](https://github.com/exercism/javascript/blob/ed04d5958be1d57da167bd978e271ed5895e89d5/exercises/practice/leap/leap.spec.js) |

## Where to look for larger programs

- Check [linear search in Python](https://github.com/TheAlgorithms/Python/blob/9059f70e80e3be3c987b9e7c20d63f5053b0d440/searches/linear_search.py) and [Rust](https://github.com/TheAlgorithms/Rust/blob/976f1cdcdab3fab85301c38b28c28e6c5c503e9a/src/searching/linear_search.rs). Decide how to represent a missing result before translating. The [Python](https://github.com/TheAlgorithms/Python/blob/9059f70e80e3be3c987b9e7c20d63f5053b0d440/LICENSE.md) and [Rust](https://github.com/TheAlgorithms/Rust/blob/976f1cdcdab3fab85301c38b28c28e6c5c503e9a/LICENSE) repositories use MIT.
- [Go's slash path package](https://github.com/golang/go/blob/203c30e5a71d9c7be4c271af79364a1120c6c541/src/path/path.go) has [table tests](https://github.com/golang/go/blob/203c30e5a71d9c7be4c271af79364a1120c6c541/src/path/path_test.go) for cleaning and joining names. Review the [BSD notice](https://github.com/golang/go/blob/203c30e5a71d9c7be4c271af79364a1120c6c541/LICENSE).
- Google's [sample shop](https://github.com/GoogleCloudPlatform/microservices-demo/tree/a90a1c8ae12a847ede134c2c2731e7af721cd437/src/checkoutservice/money) includes a library and tests for money. Review the [Apache license](https://github.com/GoogleCloudPlatform/microservices-demo/blob/a90a1c8ae12a847ede134c2c2731e7af721cd437/LICENSE) and preserve notices and changes when adapting code.

These are pinned links. Before adding a new task, check the file license, attribution and test data. Review upstream changes by commit, preserve the source and test IDs, check integer limits and error handling, and author a Blasto reference. Verify it in isolation on both targets. Keep all translations and related questions in the same practice group. Use original, separate projects for scoring.
