# 项目引导

本文件为 AI 编码助手提供执行上下文。

## 语言

始终使用中文对话。

## 背景

chronoweave — Rust 高性能通用事件驱动计算框架。`#[module]` proc macro 将 `Stream<T, C>` 函数编译为按域分发的状态机。当前处于规范先行阶段，尚无实现代码。

## 权威文档

修改架构或做设计决策前必须阅读：

- `docs/spec.md` — 语言规范
- `docs/compiler.md` — 编译器设计（Appendix A 有完整 codegen 走通）

## 执行约定

- Commit message 使用英文
- 文档使用英文
