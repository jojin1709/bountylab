FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./

# Unprivileged runtime user.
USER node

EXPOSE 18103
CMD ["node", "server.js"]
