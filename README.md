# rbxsync

Declaratively manage Roblox game passes, badges, and developer products from a single TOML config file.

rbxsync syncs your local configuration to Roblox, tracks remote state in a lockfile, detects icon changes with [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) hashing, and generates a Luau module with all your asset IDs.

## Features

- **Declarative config** - Define all your passes, badges, and products in a single `rbxsync.toml`
- **Two-way sync** - Push local changes to Roblox or pull remote state to your config and lockfile
- **Icon management** - Upload icons, detect changes via BLAKE3 hashing, download remote icons
- **Conflict detection** - Detects when remote icons differ from local and lets you choose which to keep
- **Code generation** - Generates a Luau module (+ optional TypeScript definitions) mapping resource names to asset IDs
- **Flat & nested styles** - Choose between flat path-like keys or nested tables
- **Custom codegen paths** - Remap sections and individual items to custom paths
- **Extra entries** - Inject asset IDs for manually managed assets or other universes into the generated file
- **Alpha bleed** - Applies alpha bleeding to icons before uploading (enabled by default)
- **Duplicate detection** - Warns when multiple remote resources share the same name

## Installation

### Rokit

```sh
rokit add dev-bap/rbxsync
```

## Quick Start

### From an existing experience

```sh
rbxsync init --from-remote --universe-id 123456 --api-key YOUR_API_KEY
```

This fetches all your existing passes, badges, and products, downloads their icons, and generates both the config and lockfile. You can find your universe ID in the Creator Hub under your experience's URL.

### From scratch

```sh
rbxsync init
```

This creates a `rbxsync.toml` template. Edit it with your universe ID, creator info, and resources, then run:

```sh
rbxsync sync --api-key YOUR_API_KEY
```

## Commands

<details>
<summary><code>rbxsync init</code></summary>

Initialize a new config file.

| Flag | Description |
| --- | --- |
| `--from-remote` | Populate config from existing remote resources |
| `--universe-id` | Universe ID (required with `--from-remote`) |

</details>

<details>
<summary><code>rbxsync sync</code></summary>

Sync local config to Roblox. Creates, updates, and tracks resources.

| Flag | Description |
| --- | --- |
| `--dry-run` | Show what would change without applying |
| `--only` | Only sync specific types: `passes`, `badges`, `products` (comma-separated) |
| `--badge-cost` | Expected cost in Robux when creating a badge (default: `0`) |

</details>

<details>
<summary><code>rbxsync pull</code></summary>

Pull remote state into the config and lockfile.

Remote is the source of truth: remote-visible fields (`name`, `price`, `description`, etc.) are updated in the config while config-only fields (`icon`, `path`, `regional_pricing`) are preserved. New remote resources are added to the config.

`managed_pricing` is recorded in the lockfile from what Roblox reports, but never written into the config. Roblox turns managed pricing on by itself for passes, so importing that as a declared intent would commit your config to a setting you never chose. See [Pricing](#pricing).

| Flag | Description |
| --- | --- |
| `--dry-run` | Show what remote state differs without writing anything |
| `--accept-remote` | Download remote icons and update local files |
| `--accept-local` | Keep local icons and re-upload on next sync |

</details>

<details>
<summary><code>rbxsync check</code></summary>

Validate config, check lockfile consistency, and report if anything is out of sync.

</details>

<details>
<summary><code>rbxsync rename &lt;resource&gt; &lt;old_key&gt; &lt;new_key&gt;</code></summary>

Rename a resource key in both config and lockfile. The display name is preserved automatically.

```sh
rbxsync rename passes VIP vip_pass
```

</details>

<details>
<summary><code>rbxsync list &lt;resource&gt;</code></summary>

List remote resources. `resource` is one of: `passes`, `badges`, `products`.

</details>

## Configuration

rbxsync requires a `rbxsync.toml` file in the working directory (or specify with `--config`).

```toml
[experience]
universe_id = 123456789

[experience.creator]
type = "group"         # "user" or "group"
id = 123456

[codegen]
output = "src/shared/GameIds.luau"
# typescript = false   # Also generate a .d.ts file
# style = "flat"       # "flat" (default) or "nested"

[icons]
bleed = true           # Apply alpha bleed before uploading (default: true)
dir = "icons"          # Directory for downloaded icons (default: "icons")

[passes.VIP]
name = "VIP Pass"      # explicit display name on Roblox
price = 499
description = "VIP access to exclusive areas"
icon = "icons/vip.png"

[passes.Premium]       # name defaults to "Premium"
price = 999
description = "Premium membership"
icon = "icons/premium.png"

[badges.Welcome]       # name defaults to "Welcome"
description = "Welcome to the game!"
icon = "icons/welcome.png"
enabled = true

[products.Coins100]    # name defaults to "Coins100"
price = 99
description = "100 coins"
icon = "icons/coins.png"
```

<details>
<summary><code>[experience]</code></summary>

| Field | Type | Description |
| --- | --- | --- |
| `universe_id` | `u64` | Your Roblox universe ID |
| `creator.type` | `string` | `"user"` or `"group"` |
| `creator.id` | `u64` | Your Roblox user or group ID |

</details>

<details>
<summary><code>[codegen]</code></summary>

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `output` | `string` | -- | Path to generate the Luau module (omit to disable) |
| `typescript` | `bool` | `false` | Also generate a TypeScript definition file (`.d.ts`) |
| `style` | `string` | `"flat"` | `"flat"` or `"nested"` (see [Code Generation](#code-generation)) |

</details>

<details>
<summary><code>[codegen.paths]</code></summary>

Override the default section name for each resource type. Dot-separated segments become either a prefix (flat) or nested tables (nested).

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `passes` | `string` | `"passes"` | Path for game passes |
| `badges` | `string` | `"badges"` | Path for badges |
| `products` | `string` | `"products"` | Path for developer products |

```toml
[codegen.paths]
passes = "gamepasses"
badges = "achievements"
products = "devproducts"
```

</details>

<details>
<summary><code>[codegen.extra]</code></summary>

Inject asset IDs into the generated file. Useful for manually managed assets or assets from other universes that you still want available in code.

```toml
[codegen.extra]
"passes.legacy_vip" = 1234567
"products.starter_pack" = 9876543
```

</details>

<details>
<summary><code>[icons]</code></summary>

| Field | Type | Default | Description |
| --- | --- | --- | --- |
| `bleed` | `bool` | `true` | Apply alpha bleed to images before uploading. Changing this won't invalidate the lockfile or reupload existing images |
| `dir` | `string` | `"icons"` | Directory for icons downloaded by `pull --accept-remote` |

</details>

<details>
<summary><code>[passes.&lt;name&gt;]</code></summary>

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | `string` | No | Display name (defaults to the TOML key) |
| `price` | `u64` | No | Price in Robux (omit for free) |
| `description` | `string` | No | Pass description |
| `icon` | `string` | No | Path to icon file |
| `for_sale` | `bool` | No | Whether the pass is for sale (default: `true`) |
| `managed_pricing` | `bool` | No | Enable Roblox's managed pricing. **No default**: unset leaves whatever Roblox has, which is not the same as `false`. See [Pricing](#pricing) |
| `regional_pricing` | `bool` | No | Deprecated by Roblox, superseded by `managed_pricing` (default: `false`). See [Pricing](#pricing) |
| `path` | `string` | No | Override the codegen path for this item |

</details>

<details>
<summary><code>[badges.&lt;name&gt;]</code></summary>

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | `string` | No | Display name (defaults to the TOML key) |
| `description` | `string` | No | Badge description |
| `icon` | `string` | No | Path to icon file |
| `enabled` | `bool` | No | Whether the badge is active (default: `true`) |
| `path` | `string` | No | Override the codegen path for this item |

</details>

<details>
<summary><code>[products.&lt;name&gt;]</code></summary>

| Field | Type | Required | Description |
| --- | --- | --- | --- |
| `name` | `string` | No | Display name (defaults to the TOML key) |
| `price` | `u64` | **Yes** | Price in Robux |
| `description` | `string` | No | Product description |
| `icon` | `string` | No | Path to icon file |
| `for_sale` | `bool` | No | Whether the product is for sale (default: `true`) |
| `managed_pricing` | `bool` | No | Enable Roblox's managed pricing. **No default**. A product also needs scripted prices and `GetUsersPriceLevelsAsync`. See [Pricing](#pricing) |
| `regional_pricing` | `bool` | No | Deprecated by Roblox, superseded by `managed_pricing` (default: `false`). See [Pricing](#pricing) |
| `store_page` | `bool` | No | Show on the store page (default: `false`) |
| `path` | `string` | No | Override the codegen path for this item |

</details>

## Pricing

Roblox has two settings here, and only one of them is current.

`managed_pricing` is the live one. It is Roblox's own opt-in, and it covers two automations at once: **regional pricing**, which adjusts the price by economic region down to a floor of 30% of your default, and **price optimization**, which tests price points against your experience's demand data.

`regional_pricing` is the older, narrower setting. Roblox marks it deprecated on every write endpoint and accepts only one of the two per request, so setting both is refused when the config loads:

```
Pass 'VIP': regional_pricing and managed_pricing cannot both be set.
```

### Unset is a third state, not `false`

`managed_pricing` has no default, which makes it the only boolean in this config that can be genuinely absent:

| In the file | What a sync sends |
| --- | --- |
| nothing | neither field: whatever Roblox has stays |
| `managed_pricing = true` | `isManagedPricingEnabled=true` |
| `managed_pricing = false` | `isManagedPricingEnabled=false` |
| `regional_pricing = true` | `isRegionalPricingEnabled=true` (deprecated) |

That distinction is load-bearing. Roblox turns managed pricing on by itself for passes, so a config that says nothing must send nothing: a `false` default would quietly undo that on every run, for every pass, in every project that never mentioned pricing at all.

For the same reason, a config silent on `managed_pricing` reports no diff however the lockfile reads. Stating nothing means delegating the choice, not asking for it off.

### What cannot be set from here

Whether an item ends up on price optimization or keeps your fixed price is **not** in the API. The write side is one boolean; the split lives in the Creator Hub, per item.

Measured once, on one developer product: before the opt-in Roblox reported no active automation, and setting `managed_pricing = true` turned on regional pricing alone, leaving the price fixed. One item is not a rule, and eligibility is Roblox's call.

A developer product also needs dynamically scripted prices and a `GetUsersPriceLevelsAsync` call in the experience before managed pricing does anything useful, and neither of those is something this tool can check for you.

## Authentication

rbxsync uses the [Roblox Open Cloud API](https://create.roblox.com/docs/cloud/open-cloud). Create an API key at https://create.roblox.com/dashboard/credentials.

You can provide the key via the `--api-key` flag or the `RBXSYNC_API_KEY` environment variable:

```sh
rbxsync sync --api-key YOUR_API_KEY
```

```sh
export RBXSYNC_API_KEY=YOUR_API_KEY
rbxsync sync
```

Or put it in a `.env` file next to `rbxsync.toml` (keep that file out of git):

```sh
# .env
RBXSYNC_API_KEY=YOUR_API_KEY
```

Only `RBXSYNC_API_KEY` is read from `.env`, and only from the directory of the config file
(not its parents); nothing else in the file is loaded. The `--api-key` flag takes precedence
over the environment variable, which takes precedence over `.env`.

### Required API scopes

| Resource | Scopes | Documentation |
| --- | --- | --- |
| Game Passes | `game-pass:read`, `game-pass:write` | [Game Passes API](https://create.roblox.com/docs/cloud/api/game-passes) |
| Developer Products | `developer-product:read`, `developer-product:write` | [Developer Products API](https://create.roblox.com/docs/cloud/api/developer-products) |
| Badges | `legacy-universe.badge:read`, `legacy-universe.badge:write`, `legacy-universe.badge:manage-and-spend-robux` | [Badges API](https://create.roblox.com/docs/cloud/api/badges), [Universes - Badges](https://create.roblox.com/docs/cloud/features/universes#badges) |
| Assets (icons) | `legacy-asset:manage` | [Assets](https://create.roblox.com/docs/cloud/features/assets#/) |

## Code Generation

When `codegen.output` is set, rbxsync generates a Luau module after every `sync`. The variable name is derived from the filename.

### Styles

#### Flat (default)

Items are stored with dot-separated path keys. This works well with TypeScript as the string-literal keys provide full autocomplete.

```toml
[codegen]
output = "src/shared/GameIds.luau"
style = "flat"
```

```lua
-- This file is auto-generated by rbxsync. Do not edit manually.

local GameIds = {
	["badges.Welcome"] = 98765,
	["passes.Premium"] = 67891,
	["passes.VIP"] = 67890,
	["products.Coins100"] = 11111,
}

return GameIds
```

Access: `GameIds["passes.VIP"]`

#### Nested

Items are organized into nested tables. Better for Luau since it provides direct table access without string keys.

```toml
[codegen]
output = "src/shared/GameIds.luau"
style = "nested"
```

```lua
-- This file is auto-generated by rbxsync. Do not edit manually.

local GameIds = {
	badges = {
		Welcome = 98765,
	},
	passes = {
		Premium = 67891,
		VIP = 67890,
	},
	products = {
		Coins100 = 11111,
	},
}

return GameIds
```

Access: `GameIds.passes.VIP`

### Custom paths

Use `[codegen.paths]` to remap entire sections, or per-item `path` to override individual items:

```toml
[codegen.paths]
passes = "gamepasses"
badges = "achievements"
products = "devproducts"

[products.special_offer]
price = 99
path = "shop.specials"       # overrides the section default
```

With `style = "nested"`, this produces:

```lua
local GameIds = {
	achievements = {
		Welcome = 98765,
	},
	gamepasses = {
		VIP = 67890,
	},
	devproducts = {
		Coins100 = 11111,
	},
	shop = {
		specials = {
			special_offer = 12345,
		},
	},
}
```

With `style = "flat"`:

```lua
local GameIds = {
	["achievements.Welcome"] = 98765,
	["gamepasses.VIP"] = 67890,
	["devproducts.Coins100"] = 11111,
	["shop.specials.special_offer"] = 12345,
}
```

### Extra entries

Inject asset IDs for manually managed assets or other universes into the generated file:

```toml
[codegen.extra]
"passes.legacy_vip" = 1234567
"products.starter_pack" = 9876543
```

These entries are merged alongside synced resources in the output. With `style = "flat"`:

```lua
local GameIds = {
	["passes.VIP"] = 67890,
	["passes.legacy_vip"] = 1234567,
	["products.Coins100"] = 11111,
	["products.starter_pack"] = 9876543,
}
```

### TypeScript

When `typescript = true`, a `.d.ts` file is generated alongside the Luau module:

```typescript
// This file is auto-generated by rbxsync. Do not edit manually.

declare const GameIds: {
	"badges.Welcome": number
	"passes.VIP": number
	"products.Coins100": number
}

export = GameIds
```

### Key escaping

Resource names that aren't valid Luau identifiers are automatically escaped:

```lua
["my-pass"] = 12345,
```

## Lockfile

rbxsync generates a `rbxsync.lock.toml` that tracks remote state: asset IDs, icon hashes, and metadata. Commit this file to version control.

## Icon Conflict Resolution

When you run `pull` and a remote icon differs from what's in the lockfile:

```
! pass 'VIP': icon differs from remote
  Local:  icons/vip.png (blake3: a1b2c3d4e5f6...)
  Remote: asset 100200300400500
```

Resolve with:
- `--accept-remote` -- Downloads the remote icon to your local path
- `--accept-local` -- Keeps your local icon and re-uploads it on next `sync`

## Attributions

Thank you to [Tarmac](https://github.com/Roblox/tarmac) for the alpha bleeding implementation, which was used in this project.
