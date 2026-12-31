<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: The three large squares stay solid

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

A code can be drawn with round or diamond modules. With the same shape in the three large squares, many scanners did not find the code.

## Decision

The shape that a person chooses changes the small modules only.

## What follows

- Every shape can be scanned, and a test reads each one back.
- A code never looks round as a whole.
