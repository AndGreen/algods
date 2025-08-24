#!/usr/bin/env bun

import { argv } from "node:process";

function main() {
  const args = argv.slice(2);
  if (args.includes("--help") || args.length === 0) {
    console.log("algods TS CLI: --help | hello");
    return;
  }
  if (args[0] === "hello") {
    console.log("algods TS CLI: hello");
    return;
  }
  console.error("Unknown command", args[0]);
  process.exit(1);
}

main();
