---
area: rpc
surface: eth_accounts
---

# eth_accounts

Returns the addresses of the accounts owned by the provider.

## eth_accounts.empty-local-provider

When the provider starts without owned accounts, `eth_accounts` MUST return an empty array.

- **Applies to:** newly created local L1 chains with no genesis account overrides
