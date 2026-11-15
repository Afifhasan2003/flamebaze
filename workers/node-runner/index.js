console.log("node-runner ready");

process.on("SIGINT", () => {
  console.log("node-runner shutting down...");
  process.exit(0);
});

process.on("SIGTERM", () => {
  console.log("node-runner shutting down...");
  process.exit(0);
});
