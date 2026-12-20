FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./

# Signing key for the standard tokens (random at image build).
RUN mkdir -p /app/keys /app/uploads \
    && head -c 32 /dev/urandom | base64 > /app/keys/hs256.key

# Unprivileged runtime user.
USER node

EXPOSE 8080
CMD ["node", "server.js"]
