# 项目引导

本文件为 AI 编码助手提供项目上下文，适用于 Claude Code、Gemini CLI、Copilot 等工具。

## 语言

始终使用中文进行对话和维护项目上下文。

## 项目概述

chronoweave 是一个面向 Rust 的高性能通用事件驱动计算框架。用户编写 `#[module]` 函数处理 `Stream<T, C>` 值，proc macro 将其编译为按域分发的 `Handles<C>` 状态机。初始应用场景为量化因子计算，但框架本身是领域无关的。

**当前状态**：规范先行阶段——尚无实现代码。v1 架构已完整文档化，可以开始实现。

## Crate 结构（规划中）

```text
chronoweave/              workspace 根目录
├── chronoweave/          门面 crate（re-export runtime + macro）
├── chronoweave-macros/   proc macro crate（#[module] 展开，依赖 syn/quote）
└── chronoweave-runtime/  运行时 trait（Stream, Handles<C>, InputOf/OutputOf）+ 内置 primitive（Lag, Hold, WindowSum）
```

macros crate 通过路径引用 runtime 类型来生成代码——编译时不依赖 `chronoweave-runtime`。

## 权威文档

进行架构决策前必须阅读以下文档：

- `docs/spec.md` — 语言规范：DSL 表面语法、语义模型、primitive 合约（`Lag<C,T,N>`、`Hold<From,To,T>`、`WindowSum<From,To,T>`）、错误模型
- `docs/compiler.md` — 编译器设计：IR 结构、域投影、调度、codegen 规则。**Appendix A 包含 `alpha` 示例的完整生成代码走通**

## 核心架构决策

- **Stream<T,D>**：库中定义为 phantom ZST，宏展开后完全替换
- **Primitive 共用 `Handles<C>`**：与 module 同协议，非输出域返回 `()`
- **聚合规则**：tuple/bare — arity 0→`()`，1→裸类型，N≥2→flat tuple
- **跨模块调用**：基于父模块返回类型标注的双向域推断，let 绑定无需额外标注
- **类型检查**：宏不做 Rust 类型检查，原样传递类型 token，rustc 在展开后验证
- **域提取**：对 `Stream<T, D>` 语法做 token 级 pattern match，不解析类型别名
- **泛型解析**：内置 primitive 注册表声明每个泛型参数的类别（const/type）；v1 拒绝 module 调用上的 turbofish

## 约定

- Commit message 使用英文
- 文档使用英文
- `#[primitive]`（用户自定义 primitive）推迟到 v2
- v1 不支持：反馈环、条件分支、`return` 语句、一元取反、非 Stream 参数、字面常量
