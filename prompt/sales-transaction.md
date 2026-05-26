Build complete sales transaction module for a POS system.

Tech:
- Rust
- Axum
- SQLx
- PostgreSQL

Requirements:
- transaction-safe implementation
- reduce stock automatically
- rollback on failure
- support multiple sale items
- generate invoice number
- calculate subtotal
- discount
- grand total
- payment amount
- change amount

Database tables:
- sales
- sale_items
- stock_movements

Requirements:
- use PostgreSQL transaction
- prevent negative stock
- audit stock movement
- clean architecture
- production-ready implementation

Generate:
- migration
- DTO
- repository
- service
- transaction handling
- handler
- API routes
- sample request response