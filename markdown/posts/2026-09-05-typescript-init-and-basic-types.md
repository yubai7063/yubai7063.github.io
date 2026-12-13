---
title: TypeScript 项目初始化与基本数据类型
date: 2026-09-05
tags: [TypeScript, JavaScript, 前端]
description: 从零初始化 TypeScript 项目（npm + tsc 配置），并梳理基础类型注解、数组、元组、联合类型与类型别名。
cover_ratio: 4/5
cover_color: lavender
cover_quote: 给 JavaScript 加上静态类型护栏：TypeScript 初始化与基础类型。
draft: false
---

## 初始化一个 TS 项目

从空目录开始：

1. **进入目录并初始化 npm**

```shell
cd project_dir
npm init -y
```

其中 `-y` 表示使用默认配置。

2. **安装 TS 开发工具**

```shell
npm install -D typescript tsx @types/node
```

其分别负责：

- `typescript`：提供 `tsc` 编译器；
- `tsx`：开发时直接运行 `.ts` 文件；
- `@types/node`：提供 `process`、`Buffer`、`fs` 等 Node.js API 的类型定义。

这些依赖会写入 `devDependencies`，并安装在当前项目的 `node_modules` 中，不需要使用 `-g`。

3. **创建 TypeScript 配置**

```shell
npx tsc --init
```

这会生成 `tsconfig.json`，其存在通常表示该项目是一个 typescript 目录。

将其先简化为：

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "NodeNext",
    "moduleResolution": "NodeNext",

    "rootDir": "./src",
    "outDir": "./dist",

    "strict": true,
    "esModuleInterop": true,
    "skipLibCheck": true,

    "sourceMap": true
  },
  "include": ["src"]
}
```

4. **创建入口文件**

基本目录结构为：

```text
your-project/
├── src/
│   └── index.ts
├── package.json
├── package-lock.json
└── tsconfig.json
```

`src/index.ts`：

```ts
const message: string = "Hello TypeScript";
console.log(message);
```

5. **配置运行命令**

在 `packages.json` 中添加 `scripts`：

```json
{
  "scripts": {
    "dev": "tsx watch src/index.ts",
    "build": "tsc",
    "start": "node dist/index.js",
    "typecheck": "tsc --noEmit"
  },
  "devDependencies": {
    "@types/node": "...",
    "tsx": "...",
    "typescript": "..."
  }
}
```

注意不要直接复制覆盖整个 `package.json`，只需要修改其中的 `scripts` 部分。

6. **运行项目**

开发模式，修改代码后自动重启：

```text
npm run dev
```

只运行一次：

```text
npx tsx src/index.ts
```

检查类型但不生成 JavaScript：

```text
npm run typecheck
```

编译项目：

```text
npm run build
```

编译结果会出现在：

```text
dist/index.js
```

运行编译结果：

```text
npm start
```

## TS 基础

### 数据类型

基本数据类型：string, number, boolean

arrays 数组：要指定一个类似于 `[1,2,3]` 这样的数组，可以使用 `number[]` 或者 `Array<number>` 进行创建（这会涉及到 `T<U>` 语法）。

`any`：这是一个特殊的数据类型，当不希望某个特定值导致类型检查错误的时候，可以使用该数据类型。
当某个值为 `any` 的时候，可以访问该值的所有属性（这些属性的类型也会是 `any`），可以像调用函数一样调用，也可以将其赋值给任何类型的值，或者进行其他所有在语法上允许的操作。

`noImplicitAny`：如果没有指定类型，而 TypeScript 又无法从上下文中推断出该类型，那么编译器通常会默认使用 `any` 作为该类型的值。
不过，通常应避免这样做，因为 `any` 并不经过类型检查。使用编译器标志 `noImplicitAny` 来将所有隐式的 `any` 标记为错误。

### 类型注解

当使用 `const` 、 `var` 或 `let` 来声明变量时，可以选择添加类型注解，从而明确指定该变量的类型。

```typescript
let myName: string = "alice";
```

>TypeScript 不使用“左侧标注类型”这种写法。 `int x = 0;` 类型的注解总是位于被标注的元素之后。

>不过，在大多数情况下，这并非必需的。只要有可能，TypeScript 会尝试自动推断代码中的类型。例如，变量的类型是根据其初始化值的类型来确定的。

### 函数

在声明函数时，可以在每个参数后添加类型注解，从而指定该函数接受何种类型的参数。参数类型注解应位于参数名称之后，当某个参数有类型注解时，该函数接收的参数都会经过验证，此外，也可以添加返回值的类型注解：

```ts
function greet(name: string): string{
	console.log("hello, " + name.toUpperCase() + "！！");
}
```

与变量类型注解类似，通常也不需要为函数指定返回类型注解。因为 TypeScript 会根据函数中的代码来推断其返回类型。上面示例中的类型注解其实没有任何实际作用。不过，有些代码库会为了文档记录的目的、避免意外修改，或是出于个人习惯而明确指定函数的返回类型。

### 返回 promise 的函数

如果你想为返回 Promise 的函数的返回类型添加注释，应使用 `Promise` 类型来进行标注：

```ts
async function get_favorite_number(): Promise<number> {
	return 18;
}
```

### 匿名函数

匿名函数与普通函数声明有所不同。当某个函数出现在 TypeScript 能够确定其调用方式的位置时，该函数的参数类型会自动被确定下来。例如：

```ts
const names = ['alice', 'bob', 'eve']

// 上下文类型检查会通过参数确认参数类型
names.forEach(functino(s){
	console.log(s.toUpperCase());
})

// 使用箭头函数同理
names.forEach((s) => {
	console.log(s.toUpperCase());
})

```

尽管参数 `s` 没有类型注解，TypeScript 还是利用了 `forEach` 函数的类型以及数组的推断类型来确定 `s` 的类型。这个过程被称为“上下文类型推断”，因为函数所处的上下文环境决定了它应该具有何种类型。

### 对象类型

定义一个对象类型，只需列出其各个属性及其对应的类型即可。对象类型还可以指定其部分或全部属性为可选属性。为此，只需在属性名称后加上 `?` 即可：

```ts
function printCoord(pt: {x: number; y?: number}) {
    console.log("The coordinate's x value is " + pt.x);
    console.log("The coordinate's y value is " + (pt.y !== undefined ? pt.y : "undefined"));
}

printCoord({x: 1});
```

在这里，我们用一种包含两个属性的类型来标记该参数： `x` 和 `y` 。这两个属性都属于 `number` 类型。你可以使用 `,` 或 `;` 来分隔这两个属性，而最后一个分隔符则可选。

每个属性的类型也是可选的。如果您不指定类型，系统会默认将其视为 `any` 。

在 JavaScript 中，如果你试图访问一个不存在的属性，你得到的将是 `undefined` 这个值，而不会引发运行时错误。因此，在读取某个可选属性时，你必须先检查该属性是否为 `undefined` ，然后再使用它。

### 联合类型

TypeScript 的类型系统允许你使用各种运算符，将现有的类型组合起来，从而创建出新的类型。既然我们已经知道如何定义一些类型了，那么现在就该尝试以各种有趣的方式将它们组合起来吧。

你可能会遇到的第一种类型组合方式就是“联合类型”。联合类型是由两种或更多种其他类型组合而成的类型，它所表示的值可以是这些类型中的任意一种。我们将这些类型中的每一个都称为联合类型的“成员”。

```ts
function printId(id: number | string) {
    console.log(`your id is ${id}`);
}

// 或者可以为了美观这样写：
function printId(id: 
	|number 
	| string
) {
    console.log(`your id is ${id}`);
}

```

TypeScript 只允许那些对联合体中的所有成员都有效的操作。例如，如果你有联合体 `string | number` ，那么你就不能使用那些仅在 `string` 上才可用的方法。

解决办法是缩小类型与代码之间的关联程度，就像在没有任何类型注解的 JavaScript 中那样。当 TypeScript 能够根据代码的结构来推断出某个值的更具体类型时，这种“缩小关联”的过程就发生了。

例如，TypeScript 知道，只有 `string` 这个值才拥有 `typeof` 和 `"string"` 这两个值。

```ts
function print_id (id: number | string) {
    if (typeof id === "string") {
        // In this branch, id is of type 'string'
        console.log(id.toUpperCase());
    } else {
        // In this branch, id is of type 'number'
        console.log(id.toFixed(2));
    }
}
```

### 类型别名

我们一直以来都是通过在类型注解中直接指定来使用各种对象类型和联合类型。虽然这种方式很方便，但通常情况下，我们希望多次使用同一个类型，并用同一个名称来引用它。

类型别名其实就是对某种类型的另一种命名方式而已。类型别名的语法如下：

```ts
type Point = {
	x: number,
	y: number
};

function print_point(pt: Point) {
	// codex...
}
```

实际上，类型别名可以用来为任何类型的变量命名，而不仅仅是对象类型。例如，类型别名也可以用来为联合类型命名：

```ts
type ID = number | string
```

请注意，别名只是别名而已——你不能使用类型别名来创建同一类型的不同“版本”。当你使用别名时，实际上就像你直接编写了那个被别名的类型一样。换句话说，这段代码看起来可能有些不合法，但根据 TypeScript 的规定，这是可以接受的，因为这两个类型实际上指的是同一个类型而已。

```ts
type UserInputSanitizedString = string;
function sanitizeInput(str: string): UserInputSanitizedString {
	return sanitize(str);
}
// Create a sanitized input
let userInput = sanitizeInput(getInput());
// Can still be re-assigned with a string though
userInput = "new input";
```

### 接口 interfaces

接口声明也是为对象类型命名的另一种方式：

```ts
interface Point {
	x: number,
	y: number
}

function print_point(pt: Point) {
	// codes...
}
```

就像我们上面使用类型别名时一样，这个例子中的逻辑其实与使用匿名对象类型时的逻辑完全相同。TypeScript 只关心我们传递给 `printCoord` 的值的结构——它只要求该值具有预期的属性即可。正因为 TypeScript 只关注类型的结构与功能，所以我们称其为“结构化类型系统”。

类型别名和接口非常相似，在很多情况下，你可以自由选择使用其中之一。 `interface` 的所有功能在 `type` 中也都可用。两者的主要区别在于：类型无法被重新定义以添加新属性，而接口则始终可以被扩展。

```ts
// type 需要使用 `&` 关键字进行扩展
type Animal = {
    name: string;
}

type Dog = Animal & {
    breed: string;
}

// interface 需要使用 `extends` 关键字进行扩展
interface Furniture {
    material: string;
}

interface Chair extends Furniture {
    legs: number;
}
```
