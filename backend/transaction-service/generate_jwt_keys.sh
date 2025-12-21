#!/bin/bash
# generate_jwt_keys.sh - Generate RSA key pair for JWT signing

set -e

echo "Generating RSA key pair for JWT..."

# Generate private key (2048 bits)
openssl genrsa -out jwt_private_key.pem 2048

# Extract public key from private key
openssl rsa -in jwt_private_key.pem -pubout -out jwt_public_key.pem

echo "Keys generated successfully!"
echo ""
echo "Add these to your .env file:"
echo ""
echo "JWT_PRIVATE_KEY=\"$(awk '{printf "%s\\n", $0}' jwt_private_key.pem)\""
echo ""
echo "JWT_PUBLIC_KEY=\"$(awk '{printf "%s\\n", $0}' jwt_public_key.pem)\""
echo ""
echo "  IMPORTANT:"
echo "1. Keep jwt_private_key.pem SECRET and SECURE"
echo "2. Never commit the private key to version control"
echo "3. Add jwt_*.pem to .gitignore"
echo "4. For production, use environment variables or a secrets manager"
echo ""

# Add to .gitignore if it exists
if [ -f .gitignore ]; then
    if ! grep -q "jwt_*.pem" .gitignore; then
        echo "jwt_*.pem" >> .gitignore
        echo "✅ Added jwt_*.pem to .gitignore"
    fi
fi