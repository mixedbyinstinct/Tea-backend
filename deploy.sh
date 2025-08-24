#!/bin/zsh

# Step 1: Build
echo "🔨 Building release binary..."
cargo build --release || {
  echo "❌ Build failed."
  exit 1
}

# Step 2: Check if PM2 process already exists
if pm2 list | grep -q tea-backend; then
  echo "♻️ Restarting existing PM2 process..."
  pm2 restart tea-backend
else
  echo "🚀 Starting new PM2 process..."
  pm2 start ./target/release/tea_backend --name tea-backend
fi

echo "✅ Deploy complete."
