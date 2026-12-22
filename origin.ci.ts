import { origin } from "@origin/ci";

origin({
  on: { pull_request: true, push: { branches: ["main"] } },
  jobs: {
    build: {
      name: "Build and test (linux-x64)",
      image: "rust:1.88.0-bookworm",
      steps: ["bash .github/scripts/vcs-build.sh"],
    },
  },
});
