<?php
/**
 * Helion SaaS - Configuration (Robust Version)
 */

error_reporting(E_ALL);
ini_set('display_errors', '0');
ini_set('log_errors', '1');

if (session_status() === PHP_SESSION_NONE) {
    session_start();
}

$baseDir = dirname(__DIR__);
$dataDir = $baseDir . '/data';
$cacheDir = $baseDir . '/cache';

// Ensure directories exist with proper permissions
foreach ([$dataDir, $cacheDir] as $dir) {
    if (!is_dir($dir)) {
        @mkdir($dir, 0755, true);
    }
}

// Use JSON flat-file as fallback if SQLite fails
$useSQLite = extension_loaded('sqlite3');
$jsonFile = $dataDir . '/users.json';

// Initialize JSON data if not exists
if (!file_exists($jsonFile)) {
    @file_put_contents($jsonFile, json_encode([
        'users' => [],
        'snippets' => [],
        'analytics' => []
    ]));
}

function getJSONData() {
    global $jsonFile;
    $data = @file_get_contents($jsonFile);
    return $data ? json_decode($data, true) : ['users' => [], 'snippets' => [], 'analytics' => []];
}

function saveJSONData($data) {
    global $jsonFile;
    @file_put_contents($jsonFile, json_encode($data, JSON_PRETTY_PRINT));
}

// ====== USER MANAGEMENT ======
function findUser($field, $value) {
    global $useSQLite;
    if ($useSQLite) {
        try {
            $db = new SQLite3(dirname(__DIR__) . '/data/helion.db');
            $db->busyTimeout(5000);
            initSQLite($db);
            $stmt = $db->prepare("SELECT * FROM users WHERE {$field} = :v");
            $stmt->bindValue(':v', $value);
            $result = $stmt->execute();
            return $result->fetchArray(SQLITE3_ASSOC) ?: null;
        } catch (Exception $e) {
            // Fall through to JSON
        }
    }
    $data = getJSONData();
    foreach ($data['users'] as $user) {
        if ($user[$field] === $value) return $user;
    }
    return null;
}

function createUser($email, $username, $password) {
    global $useSQLite;
    $trialEnd = time() + (7 * 86400);
    $hash = password_hash($password, PASSWORD_DEFAULT);
    
    if ($useSQLite) {
        try {
            $db = new SQLite3(dirname(__DIR__) . '/data/helion.db');
            $db->busyTimeout(5000);
            initSQLite($db);
            $stmt = $db->prepare('INSERT INTO users (email, username, password_hash, trial_ends_at, created_at) VALUES (:e, :u, :p, :t, :c)');
            $stmt->bindValue(':e', $email);
            $stmt->bindValue(':u', $username);
            $stmt->bindValue(':p', $hash);
            $stmt->bindValue(':t', $trialEnd);
            $stmt->bindValue(':c', time());
            $stmt->execute();
            return $db->lastInsertRowID();
        } catch (Exception $e) {}
    }
    
    $data = getJSONData();
    $id = count($data['users']) + 1;
    $data['users'][] = [
        'id' => $id, 'email' => $email, 'username' => $username,
        'password_hash' => $hash, 'trial_ends_at' => $trialEnd,
        'is_premium' => 0, 'is_admin' => 0, 'created_at' => time(),
        'login_count' => 0, 'status' => 'active'
    ];
    saveJSONData($data);
    return $id;
}

function updateUser($id, $fields) {
    global $useSQLite;
    if ($useSQLite) {
        try {
            $db = new SQLite3(dirname(__DIR__) . '/data/helion.db');
            $db->busyTimeout(5000);
            initSQLite($db);
            foreach ($fields as $k => $v) {
                $stmt = $db->prepare("UPDATE users SET {$k} = :v WHERE id = :id");
                $stmt->bindValue(':v', $v);
                $stmt->bindValue(':id', $id);
                $stmt->execute();
            }
            return;
        } catch (Exception $e) {}
    }
    $data = getJSONData();
    foreach ($data['users'] as &$user) {
        if ($user['id'] == $id) {
            foreach ($fields as $k => $v) $user[$k] = $v;
            break;
        }
    }
    saveJSONData($data);
}

function getAllUsers() {
    global $useSQLite;
    if ($useSQLite) {
        try {
            $db = new SQLite3(dirname(__DIR__) . '/data/helion.db');
            $db->busyTimeout(5000);
            initSQLite($db);
            $result = $db->query('SELECT * FROM users ORDER BY created_at DESC');
            $users = [];
            while ($row = $result->fetchArray(SQLITE3_ASSOC)) $users[] = $row;
            return $users;
        } catch (Exception $e) {}
    }
    return getJSONData()['users'];
}

function initSQLite($db) {
    $db->exec('
        CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            email TEXT UNIQUE, username TEXT UNIQUE,
            password_hash TEXT, created_at INTEGER, trial_ends_at INTEGER,
            is_premium INTEGER DEFAULT 0, is_admin INTEGER DEFAULT 0,
            last_login INTEGER, login_count INTEGER DEFAULT 0, status TEXT DEFAULT "active"
        )
    ');
    $db->exec('
        CREATE TABLE IF NOT EXISTS code_snippets (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER,
            title TEXT, code TEXT, language TEXT DEFAULT "helion",
            is_public INTEGER DEFAULT 1, created_at INTEGER
        )
    ');
    $db->exec('
        CREATE TABLE IF NOT EXISTS analytics (
            id INTEGER PRIMARY KEY AUTOINCREMENT, user_id INTEGER,
            event TEXT, ip TEXT, created_at INTEGER
        )
    ');
    
    // Seed admin if not exists
    $check = $db->querySingle("SELECT COUNT(*) FROM users WHERE username = 'admin'");
    if ($check == 0) {
        $stmt = $db->prepare('INSERT INTO users (email, username, password_hash, is_admin, trial_ends_at, is_premium, created_at) VALUES (:e, :u, :p, 1, 9999999999, 1, :c)');
        $stmt->bindValue(':e', 'admin@helion-lang.dev');
        $stmt->bindValue(':u', 'admin');
        $stmt->bindValue(':p', password_hash('admin123', PASSWORD_DEFAULT));
        $stmt->bindValue(':c', time());
        $stmt->execute();
    }
}

// ====== AUTH FUNCTIONS ======
function isLoggedIn() {
    return isset($_SESSION['user_id']) && $_SESSION['user_id'] > 0;
}
function isAdmin() {
    return isLoggedIn() && !empty($_SESSION['is_admin']);
}
function isTrialActive() {
    if (!isLoggedIn()) return false;
    return !empty($_SESSION['trial_ends_at']) && $_SESSION['trial_ends_at'] > time();
}
function trialDaysLeft() {
    if (!isTrialActive()) return 0;
    return ceil(($_SESSION['trial_ends_at'] - time()) / 86400);
}
function requireAuth() {
    if (!isLoggedIn()) {
        header('Location: login.php');
        exit;
    }
}
function requireAdmin() {
    requireAuth();
    if (!isAdmin()) {
        header('Location: dashboard.php');
        exit;
    }
}
function sanitize($s) {
    return htmlspecialchars(trim($s), ENT_QUOTES, 'UTF-8');
}
function logEvent($event, $userId = null) {
    global $useSQLite;
    $ip = $_SERVER['REMOTE_ADDR'] ?? null;
    $uid = $userId ?? ($_SESSION['user_id'] ?? null);
    
    if ($useSQLite) {
        try {
            $db = new SQLite3(dirname(__DIR__) . '/data/helion.db');
            $db->busyTimeout(5000);
            initSQLite($db);
            $stmt = $db->prepare('INSERT INTO analytics (user_id, event, ip, created_at) VALUES (:u, :e, :i, :c)');
            $stmt->bindValue(':u', $uid);
            $stmt->bindValue(':e', $event);
            $stmt->bindValue(':i', $ip);
            $stmt->bindValue(':c', time());
            $stmt->execute();
            return;
        } catch (Exception $e) {}
    }
    
    $data = getJSONData();
    $data['analytics'][] = [
        'user_id' => $uid, 'event' => $event, 'ip' => $ip, 'created_at' => time()
    ];
    saveJSONData($data);
}

// Pre-load admin user into JSON if not exists
$data = getJSONData();
$hasAdmin = false;
foreach ($data['users'] as $u) { if ($u['username'] === 'admin') $hasAdmin = true; }
if (!$hasAdmin) {
    $data['users'][] = [
        'id' => 1, 'email' => 'admin@helion-lang.dev', 'username' => 'admin',
        'password_hash' => password_hash('admin123', PASSWORD_DEFAULT),
        'trial_ends_at' => 9999999999, 'is_premium' => 1, 'is_admin' => 1,
        'created_at' => time(), 'login_count' => 0, 'status' => 'active'
    ];
    saveJSONData($data);
}
