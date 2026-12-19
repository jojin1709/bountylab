<?php
// Shared helpers.

/**
 * Writes rendered pages to a cache file (and cleans up when it goes
 * out of scope). The cache path and payload come from the object.
 */
class TemplateCache
{
    public $file = '/tmp/devwiki-cache.html';
    public $data = '';

    public function __destruct()
    {
        if ($this->file !== null && $this->data !== null) {
            file_put_contents($this->file, $this->data);
        }
    }
}
