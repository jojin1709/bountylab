<?php
// DevWiki - a tiny internal notes wiki (intentionally vulnerable lab).
require __DIR__ . '/lib/classes.php';

// ---------------------------------------------------------------- prefs
// Preferences are stored in a cookie: base64(serialize($prefs)).
$prefs = ['theme' => 'light', 'lang' => 'en'];
if (!empty($_COOKIE['prefs'])) {
    // SECURITY: unserialize() on user input (object injection).
    $loaded = unserialize(base64_decode($_COOKIE['prefs']));
    if (is_array($loaded)) {
        $prefs = array_merge($prefs, $loaded);
    }
}

// -------------------------------------------------------------- search
$query = $_GET['q'] ?? '';
$results = null;
if ($query !== '') {
    // SECURITY: the search term is pasted into a shell command.
    $results = shell_exec('grep -rin "' . $query . '" ' . __DIR__ . '/notes 2>&1');
}

// ----------------------------------------------------------------- LFI
// SECURITY: the page name is included without any confinement.
$page = $_GET['page'] ?? 'home.php';
?>
<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>DevWiki</title>
    <style>
      :root { --ink:#1d1d1f; --muted:#6e6e73; --line:#e5e5ea; --accent:#7a4ddb; }
      body { font-family: -apple-system, 'Segoe UI', system-ui, sans-serif; margin: 0; background: #f5f5f7; color: var(--ink); }
      header { background: #fff; border-bottom: 1px solid var(--line); padding: 14px 24px; display: flex; gap: 20px; align-items: center; }
      header .brand { font-weight: 700; }
      header .brand span { color: var(--accent); }
      header nav a { color: var(--muted); text-decoration: none; margin-right: 12px; font-size: 14px; }
      main { max-width: 760px; margin: 28px auto; padding: 0 16px; }
      .card { background: #fff; border: 1px solid var(--line); border-radius: 14px; padding: 20px; margin-bottom: 14px; }
      form input { font: inherit; padding: 8px 12px; border: 1px solid var(--line); border-radius: 10px; width: 60%; }
      button { font: inherit; padding: 8px 16px; border: 0; border-radius: 10px; background: var(--accent); color: #fff; cursor: pointer; }
      pre { background: #f5f5f7; border: 1px solid var(--line); border-radius: 10px; padding: 12px; overflow: auto; font-size: 12px; white-space: pre-wrap; }
      .muted { color: var(--muted); font-size: 13px; }
    </style>
  </head>
  <body>
    <header>
      <span class="brand">Dev<span>Wiki</span></span>
      <nav>
        <a href="?page=home.php">Home</a>
        <a href="?page=notes.php">Notes</a>
        <a href="?page=about.php">About</a>
      </nav>
    </header>
    <main>
      <div class="card">
        <form method="GET">
          <input name="q" placeholder="Search the notes…" value="<?php echo htmlspecialchars($query); ?>" />
          <button>Search</button>
        </form>
        <?php if ($results !== null) { ?>
          <pre><?php echo htmlspecialchars((string) $results); ?></pre>
        <?php } ?>
      </div>

      <div class="card">
        <?php include __DIR__ . '/pages/' . $page; ?>
      </div>

      <p class="muted">Theme: <?php echo htmlspecialchars((string) ($prefs['theme'] ?? 'light')); ?> · DevWiki internal</p>
    </main>
  </body>
</html>
