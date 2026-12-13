---
title: Node.js 运行机制与核心特性笔记
date: 2026-09-19
tags: [Node.js, JavaScript, 后端]
description: 整理 Node.js 的命令行运行方式、环境变量、模块机制、事件循环与服务端开发常见用法。
cover_ratio: 3/4
cover_color: sage
cover_quote: 把 JavaScript 带出浏览器：Node.js 运行时与核心机制速查。
draft: false
---

## 从命令行运行 Node.js 脚本

运行 Node.js 程序的常规方式是使用全局可用的 `node` 命令（安装 Node.js 后），并传入要执行的文件名。

如果你的主 Node.js 应用程序文件是 `app.js`，可以通过输入以下命令来调用它：

```text
node app.js
```

上述操作中，你明确告知 shell 使用 `node` 运行脚本。你也可以通过添加 ["shebang"](https://en.wikipedia.org/wiki/Shebang_\(Unix\)) 行，将此信息嵌入 JavaScript 文件中。"shebang" 是文件的第一行，用于告知操作系统使用哪个解释器来运行脚本。以下是 JavaScript 文件的第一行：

```text
#!/usr/bin/node
```

上面，我们明确给出了解释器的绝对路径。并非所有操作系统都在 bin 文件夹中有 `node`，但所有系统都应该有 `env`。你可以告诉操作系统运行 `env`，并将 node 作为参数传递：

```text
#!/usr/bin/env node// your javascript code
```

要使用 shebang，你的文件需要具有可执行权限。你可以通过运行以下命令为 `app.js` 赋予可执行权限：

```text
chmod u+x app.js
```

运行命令时，请确保你位于包含 `app.js` 文件的同一目录中。

## 将字符串作为参数传递给 node

要将字符串作为参数执行，可以使用 `-e` 或 `--eval "脚本"`。将后续参数作为 JavaScript 进行求值。REPL 中预定义的模块也可以在脚本中使用。

在 Windows 系统中，使用 cmd.exe 时单引号无法正常工作，因为它只识别双引号 `"` 进行引用。而在 Powershell 或 Git bash 中，单引号 `'` 和双引号 `"` 均可使用。

```shell
node -e "console.log(123)"
```

## 自动重启应用程序

从 Node.js v16 开始，内置了文件变更时自动重启应用程序的选项。这对开发环境非常有用。要使用此功能，需要向 Node.js 传递 `--watch` 标志。

```shell
node --watch app.js
```

因此，当你修改文件时，应用程序将自动重启。

## 使用 nodejs 运行任务

Node.js 提供了一个内置的任务运行器，允许你执行在 `package.json` 文件中定义的特定命令。这对于自动化重复性任务（如运行测试、构建项目或检查代码规范）尤为有用。

### 使用 `--run` 参数

`--run` 标志允许你从 `package.json` 文件的 `scripts` 部分运行指定命令。例如，如果你有以下 `package.json`：

```json
{
	"type": "module",
	"scripts": {
		"start": "node app.js",
		"test": "node --test"
	}
}
```

你可以使用 `--run` 标志运行 `test` 脚本：

```shell
node --run test
```

## 从命令行接受输入

```js
import readline from 'node:readline';

const rl = readline.createInterface({
  input: process.stdin,
  output: process.stdout,
});

rl.question(`What's your name?`, name => {
  console.log(`Hi ${name}!`);
  rl.close();
});
```

## 从 Node.js 读取环境变量

Node.js 的核心模块 `process` 提供了 `env` 属性，其中包含了进程启动时设置的所有环境变量。

以下代码运行 `app.js` 并设置了 `USER_ID` 和 `USER_KEY`。

```text
USER_ID=239482 USER_KEY=foobar node app.js
```

这将把用户 `USER_ID` 作为 **239482** 传递，把 `USER_KEY` 作为 **foobar** 传递。这种方法适用于测试，但在生产环境中，您可能需要配置一些 bash 脚本来导出变量。

> 注意：`process` 无需导入，它是 Node.js 中的全局对象。

以下示例访问了我们在上述代码中设置的 `USER_ID` 和 `USER_KEY` 环境变量。

```js
console.log(process.env.USER_ID); // "239482"
console.log(process.env.USER_KEY); // "foobar"
```

同理，你可以访问任何你设置的自定义环境变量。

## ECMAScript Modules

ECMAScript Modules 是官方标准格式，用于打包 JS 代码以供复用。Modules 使用多种 import 和 export 语句。

例如，下面的代码导出一个函数：

```js
// addTwo.mjs
function addTwo(num) {
  return num + 2;
}

export { addTwo };
```

下面的代码则是从 `addTwo.mjs` 导入函数：

```js
// app.mjs
import { addTwo } from './addTwo.mjs';

// Prints: 6
console.log(addTwo(4));
```

Node.js 完全支持当前规范中的 ECMAScript 模块以及 提供它们与其原始模块格式之间的互操作性

Nodejs 有两种模块系统：CommonJS 和 ECMAScript 模块。

通过 `.mjs`、`package.json->"type"="module"`、`input-type=module` 等方法，告诉 Node.js 将 JavaScript 解释为 ES Module，或者，可以将前面三种模式改为：`.cjs`、`commonjs`、`commonjs` 以声明使用 CommonJS。当代码缺少任一模块系统的显式标记时，Node.js 将检查模块的源代码以查找 ES 模块语法。如果找到此类语法，Node.js 将以 ES 模块的形式运行该代码；否则，它将作为 CommonJS 模块运行。

## 文件操作

### Node.js 文件路径

在你的文件中使用 `const path = require('node:path');` 包含此模块，然后就可以开始使用其方法了。

给定一个路径，你可以使用以下方法从中提取信息：

- `dirname()`：获取文件的父文件夹；
- `basename()`：获取文件的文件名部分；
- `extname()`：获取文件的扩展名；

```js
import path from 'node:path';

const notes = '/users/joe/notes.txt';

path.dirname(notes); // /users/joe
path.basename(notes); // notes.txt
path.extname(notes); // .txt
```

可以通过给 `basename` 指定第二个参数来获取不带扩展名的文件名：

```js
path.basename(notes, path.extname(notes)); // notes
```

### 路径操作

可以使用 `path.join()` 连接路径的两个或多个部分：

```js
const name = 'joe';
path.join('/', 'users', name, 'notes.txt'); // '/users/joe/notes.txt'
```

可以使用 `path.resolve()` 计算相对路径的绝对路径：

```js
path.resolve('joe.txt'); // '/Users/joe/joe.txt' if run from my home folder
```

在这种情况下，Node.js 只会将 `/joe.txt` 附加到当前工作目录。如果你指定了第二个参数 folder， `resolve` 将会使用第一个参数作为第二个参数的基准：

```js
path.resolve('tmp', 'joe.txt'); // '/Users/joe/tmp/joe.txt' if run from my home folder
```

如果第一个参数以斜杠开头，那就意味着它是一个绝对路径：

```js
path.resolve('/etc', 'joe.txt'); // '/etc/joe.txt'
```

`path.normalize()` 是另一个有用的函数，它会尝试计算实际路径，当路径中包含像 `.` 或 `..` 这样的相对指定符，或者双斜杠时：

```js
path.normalize('/users/joe/..//test.txt'); // '/users/test.txt'
```

resolve 和 normalize 都不会检查路径是否存在。它们只是根据获取到的信息来计算路径。

### 读取文件

在 Node.js 中读取文件的最简单方法是使用 `fs.readFile()` 方法，传入文件路径、编码和一个回调函数，该函数将接收文件数据（以及错误）：

```js
import fs from 'node:fs';

fs.readFile('/Users/joe/test.txt', 'utf8', (err, data) => {
  if (err) {
    console.error(err);
    return;
  }
  console.log(data);
});
```

或者可以使用同步版本 `fs.readFileSync()` ：

```js
try {
	const data = fs.readFileSync("text.txt", 'utf-8');
	console.log(data);
} catch (err) {
	console.error(err);
}
```

还可以使用由 `fs/promises` 模块提供的基于 Promise 的 `fsPromises.readFile()` 方法：

```js
import fs from 'node:fs/promises';

try {
  const data = await fs.readFile('/Users/joe/test.txt', { encoding: 'utf8' });
  console.log(data);
} catch (err) {
  console.error(err);
}
```

`fs.readFile()` 、 `fs.readFileSync()` 和 `fsPromises.readFile()` 这三者都会在返回数据之前将文件完整内容读取到内存中。这意味着大文件将对内存消耗和程序的执行速度产生重大影响。

在这种情况下，**更好的选择是使用流来读取文件内容**，因为这样更节省内存。

```js
import fs from 'fs';
import { pipeline } from 'node:stream/promises';
import path from 'path';

const fileUrl = 'https://www.gutenberg.org/files/2701/2701-0.txt';
const outputFilePath = path.join(process.cwd(), 'moby.md');

async function downloadFile(url, outputPath) {
  const response = await fetch(url);

  if (!response.ok || !response.body) {
    // consuming the response body is mandatory: https://undici.nodejs.org/#/?id=garbage-collection
    await response.body?.cancel();
    throw new Error(`Failed to fetch ${url}. Status: ${response.status}`);
  }

  const fileStream = fs.createWriteStream(outputPath);
  console.log(`Downloading file from ${url} to ${outputPath}`);

  await pipeline(response.body, fileStream);
  console.log('File downloaded successfully');
}

async function readFile(filePath) {
  const readStream = fs.createReadStream(filePath, { encoding: 'utf8' });

  try {
    for await (const chunk of readStream) {
      console.log('--- File chunk start ---');
      console.log(chunk);
      console.log('--- File chunk end ---');
    }
    console.log('Finished reading the file.');
  } catch (error) {
    console.error(`Error reading file: ${error.message}`);
  }
}

try {
  await downloadFile(fileUrl, outputFilePath);
  await readFile(outputFilePath);
} catch (error) {
  console.error(`Error: ${error.message}`);
}
```

### 写入文件

在 Node.js 中写入文件的最简单方法是使用 `fs.writeFile()` 方法，传入文件路径、写入内容和回调函数：

```js
import fs from 'node:fs';

const content = 'Some content!';

fs.writeFile('/Users/joe/test.txt', content, err => {
  if (err) {
    console.error(err);
  } else {
    // 文件写入成功
  }
});
```

或者可以使用同步版本 `fs.writeFileSync()`：

```js
import fs from 'node:fs';

const content = 'Some content!';

try {
  fs.writeFileSync('/Users/joe/test.txt', content);
  // 文件写入成功
} catch (err) {
  console.error(err);
}
```

还可以使用由 `fs/promises` 模块提供的基于 Promise 的 `fsPromises.writeFile()` 方法：

```js
import fs from 'node:fs/promises';

async function example() {
  try {
    const content = 'Some content!';
    await fs.writeFile('/Users/joe/test.txt', content);
  } catch (err) {
    console.log(err);
  }
}

example();
```

> 注意：默认情况下，如果文件已存在，此 API 会**替换文件内容**。

可以通过指定 flag 来修改默认行为：

```js
fs.writeFile('/Users/joe/test.txt', content, { flag: 'a+' }, err => {});
```

可能用到的 flag 有：

| Flag | 说明 | 文件不存在时是否创建？ |
|------|------|------------------------|
| `r+` | 打开文件用于**读取**和**写入** | ❌ |
| `w+` | 打开文件用于**读取**和**写入**；将流定位到文件**开头** | ✅ |
| `a` | 打开文件用于**写入**；将流定位到文件**末尾** | ✅ |
| `a+` | 打开文件用于**读取**和**写入**；将流定位到文件**末尾** | ✅ |

> 更多 flag 可在 [fs 文档](https://nodejs.org/api/fs.html#file-system-flags) 中查看。

### 追加内容到文件

当不想覆盖文件而是向其追加内容时，追加功能非常有用。可以使用 `fs.appendFile()`（及其同步版本 `fs.appendFileSync()`）将内容追加到文件末尾：

```js
import fs from 'node:fs';

const content = 'Some content!';

fs.appendFile('file.log', content, err => {
  if (err) {
    console.error(err);
  } else {
    // 完成！
  }
});
```

使用 Promise 版本的 `fsPromises.appendFile()` 示例：

```js
import fs from 'node:fs/promises';

async function example() {
  try {
    const content = 'Some content!';
    await fs.appendFile('/Users/joe/test.txt', content);
  } catch (err) {
    console.log(err);
  }
}

example();
```

## 文件夹操作

Node.js 的核心模块 `fs` 提供了许多便捷的方法来操作文件夹。

### 检查文件夹是否存在

可以使用 `fs.access()`（及其 Promise 版本 `fsPromises.access()`）来检查文件夹是否存在，以及 Node.js 是否有权限访问它。

### 创建新文件夹

可以使用 `fs.mkdir()`、`fs.mkdirSync()` 或 `fsPromises.mkdir()` 来创建新文件夹。

```js
import fs from 'node:fs';

const folderName = '/Users/joe/test';

try {
  if (!fs.existsSync(folderName)) {
    fs.mkdirSync(folderName);
  }
} catch (err) {
  console.error(err);
}
```

### 读取目录内容

可以使用 `fs.readdir()`、`fs.readdirSync()` 或 `fsPromises.readdir()` 来读取目录的内容。

以下代码读取文件夹的内容（包括文件和子文件夹），并返回它们的相对路径：

```js
import fs from 'node:fs';

const folderPath = '/Users/joe';

fs.readdirSync(folderPath);
```

可以通过 `path.join()` 获取完整路径：

```js
import fs from 'node:fs';
import path from 'node:path';

fs.readdirSync(folderPath).map(fileName => {
  return path.join(folderPath, fileName);
});
```

还可以过滤结果，只返回文件而排除文件夹：

```js
import fs from 'node:fs';
import path from 'node:path';

const isFile = fileName => {
  return fs.lstatSync(fileName).isFile();
};

fs.readdirSync(folderPath)
  .map(fileName => {
    return path.join(folderPath, fileName);
  })
  .filter(isFile);
```

### 重命名文件夹

可以使用 `fs.rename()`、`fs.renameSync()` 或 `fsPromises.rename()` 来重命名文件夹。第一个参数是当前路径，第二个参数是新路径。

回调版本：

```js
import fs from 'node:fs';

fs.rename('/Users/joe', '/Users/roger', err => {
  if (err) {
    console.error(err);
  }
  // 完成
});
```

同步版本：

```js
import fs from 'node:fs';

try {
  fs.renameSync('/Users/joe', '/Users/roger');
} catch (err) {
  console.error(err);
}
```

基于 Promise 的版本：

```js
import fs from 'node:fs/promises';

async function example() {
  try {
    await fs.rename('/Users/joe', '/Users/roger');
  } catch (err) {
    console.log(err);
  }
}

example();
```

### 删除文件夹

可以使用 `fs.rmdir()`、`fs.rmdirSync()` 或 `fsPromises.rmdir()` 来删除文件夹。

```js
import fs from 'node:fs';

fs.rmdir(dir, err => {
  if (err) {
    throw err;
  }

  console.log(`${dir} is deleted!`);
});
```

要删除包含内容的文件夹，可以使用 `fs.rm()` 并传入 `{ recursive: true }` 选项来递归删除内容。

传入 `{ recursive: true, force: true }` 可以在文件夹不存在时忽略异常。

```js
import fs from 'node:fs';

fs.rm(dir, { recursive: true, force: true }, err => {
  if (err) {
    throw err;
  }

  console.log(`${dir} is deleted!`);
});
```

### 方法总结

| 任务 | 异步（回调） | 同步 | 基于 Promise |
|------|-------------|------|-------------|
| 检查是否存在 | `fs.access()` | — | `fsPromises.access()` |
| 创建目录 | `fs.mkdir()` | `fs.mkdirSync()` | `fsPromises.mkdir()` |
| 读取目录 | `fs.readdir()` | `fs.readdirSync()` | `fsPromises.readdir()` |
| 重命名文件夹 | `fs.rename()` | `fs.renameSync()` | `fsPromises.rename()` |
| 删除空文件夹 | `fs.rmdir()` | `fs.rmdirSync()` | `fsPromises.rmdir()` |
| 删除含内容的文件夹 | `fs.rm()` 配合 `{ recursive: true }` | — | — |
