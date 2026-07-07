<?php
/**
 * Helion Studio - Crypto Payment Verification API
 * Handles submission, verification, and status checks for crypto payments
 */
require_once __DIR__ . '/../api/config.php';
header('Content-Type: application/json');

$action = $_POST['action'] ?? $_GET['action'] ?? '';
$isAjax = !empty($_SERVER['HTTP_X_REQUESTED_WITH']) || $_SERVER['REQUEST_METHOD'] === 'POST';

// ====== SUBMIT PAYMENT (AJAX fallback) ======
if ($action === 'submit') {
    if (!isLoggedIn()) {
        http_response_code(401);
        echo json_encode(['error' => 'Not authenticated']);
        exit;
    }
    
    $chain = trim($_POST['chain'] ?? '');
    $txHash = trim($_POST['tx_hash'] ?? '');
    $plan = $_POST['plan'] ?? '6month';
    
    if (!in_array($chain, array_keys($cryptoWallets ?? []))) {
        http_response_code(400);
        echo json_encode(['error' => 'Invalid chain']);
        exit;
    }
    
    if (strlen($txHash) < 10) {
        http_response_code(400);
        echo json_encode(['error' => 'Invalid transaction hash']);
        exit;
    }
    
    $prices = $cryptoPrices ?? [];
    $amount = $prices[$plan]['usd'] ?? 50;
    
    // Check for duplicate
    $existing = getCryptoPayments(null, 9999);
    foreach ($existing as $p) {
        if (strcasecmp($p['tx_hash'], $txHash) === 0) {
            http_response_code(409);
            echo json_encode(['error' => 'This transaction hash has already been submitted']);
            exit;
        }
    }
    
    $paymentId = createCryptoPayment($_SESSION['user_id'], $chain, $amount, $txHash, $plan);
    if (!$paymentId) {
        http_response_code(500);
        echo json_encode(['error' => 'Failed to create payment record']);
        exit;
    }
    
    // Send admin email
    try {
        require_once __DIR__ . '/mailer.php';
        $mailer = new HelionMailer();
        $user = findUser('id', $_SESSION['user_id']);
        $blocks = [
            '<p style="color:#e2e8f0;font-size:1rem;line-height:1.6;margin:0;">A new crypto payment has been submitted for verification.</p>',
            '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>User:</strong> ' . sanitize($user['username'] ?? 'unknown') . ' (' . sanitize($user['email'] ?? '') . ')</p>',
            '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>Chain:</strong> ' . sanitize($chain) . '</p>',
            '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>Amount:</strong> $' . $amount . '</p>',
            '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>TX Hash:</strong> ' . sanitize($txHash) . '</p>'
        ];
        $adminUser = findUser('username', 'admin');
        if ($adminUser) {
            $mailer->send($adminUser['email'], 'New Crypto Payment - Verification Required', $mailer->buildEmail('New Crypto Payment', $blocks));
        }
    } catch (Exception $e) {}
    
    echo json_encode([
        'success' => true,
        'payment_id' => $paymentId,
        'message' => 'Transaction submitted for verification. An admin will review it shortly.'
    ]);
    exit;
}

// ====== ADMIN: VERIFY PAYMENT ======
if ($action === 'verify') {
    requireAdmin();
    
    $paymentId = (int)($_POST['payment_id'] ?? $_GET['payment_id'] ?? 0);
    if (!$paymentId) {
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['error'] = 'Missing payment ID';
            header('Location: ../pages/admin.php');
            exit;
        }
        http_response_code(400);
        echo json_encode(['error' => 'Missing payment ID']);
        exit;
    }
    
    $result = verifyCryptoPayment($paymentId, $_SESSION['user_id']);
    if ($result) {
        // Notify user
        try {
            $payment = getCryptoPayment($paymentId);
            if ($payment) {
                $user = findUser('id', $payment['user_id']);
                if ($user) {
                    require_once __DIR__ . '/mailer.php';
                    $mailer = new HelionMailer();
                    $blocks = [
                        '<p style="color:#e2e8f0;font-size:1rem;line-height:1.6;margin:0;">Hi ' . sanitize($user['username']) . ',</p>',
                        '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;">Your crypto payment has been verified and your Helion Premium account is now active!</p>',
                        '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;">Thank you for supporting Helion.</p>'
                    ];
                    $mailer->send($user['email'], 'Crypto Payment Verified - Helion Premium', $mailer->buildEmail('Payment Verified', $blocks));
                }
            }
        } catch (Exception $e) {}
        
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['success'] = 'Payment verified and user upgraded.';
            header('Location: ../pages/admin.php');
            exit;
        }
        echo json_encode(['success' => true, 'message' => 'Payment verified and user upgraded.']);
    } else {
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['error'] = 'Payment not found or already processed.';
            header('Location: ../pages/admin.php');
            exit;
        }
        http_response_code(400);
        echo json_encode(['error' => 'Payment not found or already processed']);
    }
    exit;
}

// ====== ADMIN: REJECT PAYMENT ======
if ($action === 'reject') {
    requireAdmin();
    
    $paymentId = (int)($_POST['payment_id'] ?? $_GET['payment_id'] ?? 0);
    $reason = trim($_POST['reason'] ?? $_GET['reason'] ?? '');
    
    if (!$paymentId) {
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['error'] = 'Missing payment ID';
            header('Location: ../pages/admin.php');
            exit;
        }
        http_response_code(400);
        echo json_encode(['error' => 'Missing payment ID']);
        exit;
    }
    
    $result = rejectCryptoPayment($paymentId, $_SESSION['user_id'], $reason);
    if ($result) {
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['success'] = 'Payment rejected.';
            header('Location: ../pages/admin.php');
            exit;
        }
        echo json_encode(['success' => true, 'message' => 'Payment rejected.']);
    } else {
        if (empty($_SERVER['HTTP_X_REQUESTED_WITH'])) {
            $_SESSION['error'] = 'Payment not found or already processed.';
            header('Location: ../pages/admin.php');
            exit;
        }
        http_response_code(400);
        echo json_encode(['error' => 'Payment not found or already processed']);
    }
    exit;
}

// ====== GET PAYMENT STATUS (for polling) ======
if ($action === 'status') {
    if (!isLoggedIn()) {
        http_response_code(401);
        echo json_encode(['error' => 'Not authenticated']);
        exit;
    }
    
    $paymentId = (int)($_GET['payment_id'] ?? 0);
    if ($paymentId) {
        $payment = getCryptoPayment($paymentId);
        if ($payment && ($payment['user_id'] == $_SESSION['user_id'] || isAdmin())) {
            echo json_encode([
                'success' => true,
                'payment' => [
                    'id' => $payment['id'],
                    'status' => $payment['status'],
                    'chain' => $payment['chain'],
                    'amount_usd' => $payment['amount_usd'],
                    'tx_hash' => $payment['tx_hash'],
                    'created_at' => $payment['created_at'],
                    'verified_at' => $payment['verified_at'] ?? null
                ]
            ]);
            exit;
        }
    }
    
    // Return all user payments
    $payments = getUserCryptoPayments($_SESSION['user_id']);
    echo json_encode([
        'success' => true,
        'payments' => array_map(fn($p) => [
            'id' => $p['id'],
            'status' => $p['status'],
            'chain' => $p['chain'],
            'amount_usd' => $p['amount_usd'],
            'tx_hash' => $p['tx_hash'],
            'created_at' => $p['created_at'],
            'verified_at' => $p['verified_at'] ?? null
        ], $payments)
    ]);
    exit;
}

// ====== ADMIN: LIST ALL PAYMENTS ======
if ($action === 'list') {
    requireAdmin();
    
    $status = $_GET['status'] ?? null;
    $limit = (int)($_GET['limit'] ?? 100);
    $payments = getCryptoPayments($status, $limit);
    
    echo json_encode([
        'success' => true,
        'payments' => $payments,
        'stats' => getCryptoStats()
    ]);
    exit;
}

// Unknown action
http_response_code(400);
echo json_encode(['error' => 'Unknown action']);
