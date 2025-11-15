# 📊 Cleanup Dependency Map

## Critical Dependencies Found

### 1. Backend Dependencies

#### ✅ Files Using Old KuCoin Client
```rust
src/exchange/mod.rs:11
└── pub use kucoin::KuCoinClient;
    → NEEDS UPDATE TO: pub use kucoin_real::RealKuCoinClient as KuCoinClient;
```

#### ✅ Files Using Old Trading API
```
No active references found - SAFE TO REMOVE
```

### 2. Frontend Dependencies

#### ⚠️ Files Using Old API Service
```typescript
frontend/src/hooks/usePerformanceStream.ts:2
└── import ApiService from '../services/api.service';
    → NEEDS UPDATE TO: import ApiService from '../services/ApiService';
```

#### ℹ️ Files Mentioning BulletproofWebSocketManager
```typescript
frontend/src/services/ApiService.ts:229 (comment only)
└── // WebSocket connection is now handled by BulletproofWebSocketManager
    → UPDATE COMMENT TO: // WebSocket connection is now handled by FixedWebSocketManager
```

---

## 🔧 Required Import Updates

### Before Running Cleanup Script

1. **Update `src/exchange/mod.rs`:**
```rust
// OLD
pub use kucoin::KuCoinClient;

// NEW  
pub use kucoin_real::RealKuCoinClient as KuCoinClient;
```

2. **Update `frontend/src/hooks/usePerformanceStream.ts`:**
```typescript
// OLD
import ApiService from '../services/api.service';

// NEW
import ApiService from '../services/ApiService';
```

3. **Update comment in `frontend/src/services/ApiService.ts`:**
```typescript
// OLD
// WebSocket connection is now handled by BulletproofWebSocketManager

// NEW
// WebSocket connection is now handled by FixedWebSocketManager
```

---

## ✅ Safe to Remove (No Dependencies)

### Backend Files
- ✅ `src/api/trading_api.rs` - No active imports
- ✅ `src/strategies/*.rs` - Isolated empty stubs

### Frontend Files  
- ⚠️ `frontend/src/services/api.service.ts` - One import needs update first
- ⚠️ `frontend/src/services/BulletproofWebSocketManager.ts` - Comment reference only

### Documentation Files
- ✅ All documentation files - No code dependencies

---

## 📋 Pre-Cleanup Checklist

- [ ] Update `src/exchange/mod.rs` import
- [ ] Update `frontend/src/hooks/usePerformanceStream.ts` import  
- [ ] Update comment in `frontend/src/services/ApiService.ts`
- [ ] Commit current changes
- [ ] Run cleanup script
- [ ] Verify compilation
- [ ] Run tests

---

## 🚀 Quick Fix Commands

```bash
# Fix backend import
sed -i 's/pub use kucoin::KuCoinClient/pub use kucoin_real::RealKuCoinClient as KuCoinClient/' src/exchange/mod.rs

# Fix frontend import
sed -i "s/from '..\/services\/api.service'/from '..\/services\/ApiService'/" frontend/src/hooks/usePerformanceStream.ts

# Fix comment
sed -i 's/BulletproofWebSocketManager/FixedWebSocketManager/' frontend/src/services/ApiService.ts
```

---

*Generated: November 15, 2025*
