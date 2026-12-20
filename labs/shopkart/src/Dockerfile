FROM node:22-alpine
WORKDIR /app

COPY package.json ./
RUN npm install --omit=dev

COPY *.js ./
COPY public ./public

# Order receipts served by the file proxy, and data that must stay private.
RUN mkdir -p /app/files /app/secret \
    && printf 'ShopKart receipt #1 - 1x Widget - 9.99\n' > /app/files/receipt-1.txt \
    && printf 'FLAG{p4th_tr4v3rs4l_r34ds_0uts1d3_th3_b4s3_d1r}\n' > /app/secret/flag.txt

# Unprivileged runtime user.
USER node

EXPOSE 8080
CMD ["node", "server.js"]
