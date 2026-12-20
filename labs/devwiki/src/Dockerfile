FROM php:8.3-apache

COPY html/ /var/www/html/

# Data the app must never expose.
RUN mkdir -p /var/www/secret \
    && printf 'FLAG{lfi_1nclud3s_0uts1d3_th3_p4g3s_d1r}\n' > /var/www/secret/flag1.txt \
    && printf 'FLAG{php_0bj3ct_1nj3ct10n_t0_w3bsh3ll}\n' > /var/www/secret/flag2.txt \
    && printf 'FLAG{c0mm4nd_1nj3ct10n_1n_th3_s34rch}\n' > /var/www/secret/flag3.txt \
    && chown -R www-data:www-data /var/www/html \
    # Kept outside the docroot: the runtime seeds a writable tmpfs docroot from it.
    && cp -a /var/www/html /opt/devwiki-template

EXPOSE 80
