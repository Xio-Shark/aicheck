const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const https = require("node:https");
const { spawnSync } = require("node:child_process");

const projectRoot = __dirname;
const binDir = path.join(projectRoot, "bin");
const packageJson = require(path.join(projectRoot, "package.json"));

const platformKey = `${process.platform}-${process.arch}`;
const targetMap = {
  "linux-x64": {
    target: "x86_64-unknown-linux-gnu",
    ext: "tar.gz",
    binaryName: "aidoc",
  },
  "darwin-x64": {
    target: "x86_64-apple-darwin",
    ext: "tar.gz",
    binaryName: "aidoc",
  },
  "darwin-arm64": {
    target: "aarch64-apple-darwin",
    ext: "tar.gz",
    binaryName: "aidoc",
  },
  "win32-x64": {
    target: "x86_64-pc-windows-msvc",
    ext: "zip",
    binaryName: "aidoc.exe",
  },
};

function fail(message) {
  console.error(`[aidoc postinstall] ${message}`);
  process.exit(1);
}

function ensureDir(dirPath) {
  fs.mkdirSync(dirPath, { recursive: true });
}

function copyFromLocalBinary(localPath, outputPath) {
  if (!fs.existsSync(localPath)) {
    fail(`AIDOC_BINARY_PATH not found: ${localPath}`);
  }
  fs.copyFileSync(localPath, outputPath);
}

function download(url, destinationPath) {
  return new Promise((resolve, reject) => {
    const request = https.get(
      url,
      { headers: { "User-Agent": "@aidoc/cli postinstall" } },
      (response) => {
        if (
          response.statusCode &&
          response.statusCode >= 300 &&
          response.statusCode < 400 &&
          response.headers.location
        ) {
          response.resume();
          download(response.headers.location, destinationPath)
            .then(resolve)
            .catch(reject);
          return;
        }

        if (response.statusCode !== 200) {
          response.resume();
          reject(
            new Error(`download failed: status=${response.statusCode} url=${url}`)
          );
          return;
        }

        const output = fs.createWriteStream(destinationPath);
        response.pipe(output);
        output.on("finish", () => {
          output.close();
          resolve();
        });
        output.on("error", reject);
      }
    );

    request.on("error", reject);
    request.setTimeout(30000, () => {
      request.destroy(new Error(`download timeout: ${url}`));
    });
  });
}

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit" });
  if (result.error) {
    fail(result.error.message);
  }
  if (result.status !== 0) {
    fail(`${command} exited with status ${result.status}`);
  }
}

function extractArchive(archivePath, target, outputPath) {
  if (target.ext === "tar.gz") {
    run("tar", ["-xzf", archivePath, "-C", binDir]);
    return;
  }

  if (target.ext === "zip") {
    const powershell = process.env.ComSpec ? "powershell" : "pwsh";
    run(powershell, [
      "-NoProfile",
      "-Command",
      `Expand-Archive -Path "${archivePath}" -DestinationPath "${binDir}" -Force`,
    ]);
    return;
  }

  fail(`unsupported archive format: ${target.ext}`);
}

async function main() {
  const target = targetMap[platformKey];
  if (!target) {
    fail(`unsupported platform: ${platformKey}`);
  }

  ensureDir(binDir);
  const outputPath = path.join(binDir, target.binaryName);

  if (process.env.AIDOC_BINARY_PATH) {
    copyFromLocalBinary(process.env.AIDOC_BINARY_PATH, outputPath);
  } else {
    const version = packageJson.version;
    const tag = `v${version}`;
    const baseUrl =
      process.env.AIDOC_RELEASE_BASE_URL ||
      "https://github.com/aidoc/aidoc/releases/download";
    const archiveName = `aidoc-v${version}-${target.target}.${target.ext}`;
    const archivePath = path.join(os.tmpdir(), archiveName);
    const archiveUrl = `${baseUrl}/${tag}/${archiveName}`;

    await download(archiveUrl, archivePath);
    extractArchive(archivePath, target, outputPath);
    fs.rmSync(archivePath, { force: true });
  }

  if (!fs.existsSync(outputPath)) {
    fail(`binary not found after install: ${outputPath}`);
  }

  if (process.platform !== "win32") {
    fs.chmodSync(outputPath, 0o755);
  }
}

main().catch((error) => {
  fail(error.message);
});
