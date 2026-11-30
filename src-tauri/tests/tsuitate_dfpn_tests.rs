use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;

use serde::Deserialize;
use tsuitate_solver_lib::shogi::position::Position;
use tsuitate_solver_lib::shogi::types::*;
use tsuitate_solver_lib::solver::metaposition::MetaPosition;
use tsuitate_solver_lib::solver::solution::{Observation, SolutionNode};
use tsuitate_solver_lib::solver::tsuitate_dfpn::{TsuitateDfpnResult, TsuitateDfpnSolver};

/// sample-questions の JSON 形式
#[derive(Debug, Deserialize)]
struct QuestionJson {
    board: Vec<BoardPiece>,
    #[serde(default)]
    sente_hand: Vec<HandPieceJson>,
}

#[derive(Debug, Deserialize)]
struct BoardPiece {
    file: u8,
    rank: u8,
    color: String,
    kind: String,
}

#[derive(Debug, Deserialize)]
struct HandPieceJson {
    kind: String,
    count: u8,
}

const MAX_PIECES: [(PieceKind, u8); 7] = [
    (PieceKind::Rook, 2),
    (PieceKind::Bishop, 2),
    (PieceKind::Gold, 4),
    (PieceKind::Silver, 4),
    (PieceKind::Knight, 4),
    (PieceKind::Lance, 4),
    (PieceKind::Pawn, 18),
];

fn parse_piece_kind(s: &str) -> PieceKind {
    match s {
        "king" => PieceKind::King,
        "rook" => PieceKind::Rook,
        "bishop" => PieceKind::Bishop,
        "gold" => PieceKind::Gold,
        "silver" => PieceKind::Silver,
        "knight" => PieceKind::Knight,
        "lance" => PieceKind::Lance,
        "pawn" => PieceKind::Pawn,
        "promoted_rook" => PieceKind::PromotedRook,
        "promoted_bishop" => PieceKind::PromotedBishop,
        "promoted_silver" => PieceKind::PromotedSilver,
        "promoted_knight" => PieceKind::PromotedKnight,
        "promoted_lance" => PieceKind::PromotedLance,
        "promoted_pawn" => PieceKind::PromotedPawn,
        _ => panic!("Unknown piece kind: {}", s),
    }
}

fn parse_color(s: &str) -> Color {
    match s {
        "sente" => Color::Sente,
        "gote" => Color::Gote,
        _ => panic!("Unknown color: {}", s),
    }
}

fn load_question(path: &std::path::Path) -> Position {
    let json_str = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", path.display(), e));
    let q: QuestionJson = serde_json::from_str(&json_str)
        .unwrap_or_else(|e| panic!("Failed to parse {}: {}", path.display(), e));

    let mut pos = Position::new();
    let mut used_counts = [0u8; 7];

    for bp in &q.board {
        let kind = parse_piece_kind(&bp.kind);
        let color = parse_color(&bp.color);
        pos.set_piece(Square::new(bp.file, bp.rank), Piece::new(color, kind));

        let base_kind = kind.unpromoted();
        if base_kind != PieceKind::King {
            let idx = hand_kind_index(base_kind);
            used_counts[idx] += 1;
        }
    }

    for hp in &q.sente_hand {
        let kind = parse_piece_kind(&hp.kind);
        for _ in 0..hp.count {
            pos.sente_hand.add(kind);
        }
        let idx = hand_kind_index(kind);
        used_counts[idx] += hp.count;
    }

    for &(kind, max) in &MAX_PIECES {
        let idx = hand_kind_index(kind);
        let remaining = max.saturating_sub(used_counts[idx]);
        for _ in 0..remaining {
            pos.gote_hand.add(kind);
        }
    }

    pos.side_to_move = Color::Sente;
    pos
}

fn hand_kind_index(kind: PieceKind) -> usize {
    match kind {
        PieceKind::Rook => 0,
        PieceKind::Bishop => 1,
        PieceKind::Gold => 2,
        PieceKind::Silver => 3,
        PieceKind::Knight => 4,
        PieceKind::Lance => 5,
        PieceKind::Pawn => 6,
        _ => panic!("Not a hand piece kind: {:?}", kind),
    }
}

fn sample_questions_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("sample-questions")
}

fn no_cancel() -> Arc<AtomicBool> {
    Arc::new(AtomicBool::new(false))
}

fn cancel_after(secs: u64) -> Arc<AtomicBool> {
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(secs));
        cancel_clone.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    cancel
}

/// 問題1: 衝立df-pnで詰みを証明する
#[test]
#[ignore]
fn tsuitate_dfpn_question_01() {
    let path = sample_questions_dir().join("1.json");
    let pos = load_question(&path);
    let meta = MetaPosition::new(pos);

    let cancel = cancel_after(60);
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);

    let start = Instant::now();
    let result = solver.solve(&meta);
    let elapsed = start.elapsed();

    println!(
        "問題1: result={:?}, nodes={}, or_table={}, and_table={}, time={:.3}s",
        result,
        solver.nodes_searched,
        0, // table sizes not exposed, just show nodes
        0,
        elapsed.as_secs_f64(),
    );

    assert_eq!(
        result,
        TsuitateDfpnResult::Proven,
        "問題1は詰みが存在するので Proven になるはず"
    );
}

/// 問題2: 衝立df-pnで詰みを証明する
#[test]
#[ignore]
fn tsuitate_dfpn_question_02() {
    let path = sample_questions_dir().join("2.json");
    let pos = load_question(&path);
    let meta = MetaPosition::new(pos);

    let cancel = cancel_after(60);
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);

    let start = Instant::now();
    let result = solver.solve(&meta);
    let elapsed = start.elapsed();

    println!(
        "問題2: result={:?}, nodes={}, time={:.3}s",
        result, solver.nodes_searched, elapsed.as_secs_f64(),
    );

    assert_eq!(
        result,
        TsuitateDfpnResult::Proven,
        "問題2は詰みが存在するので Proven になるはず"
    );
}

/// 複数問題を一括テスト
#[test]
#[ignore]
fn tsuitate_dfpn_batch() {
    let questions: Vec<u32> = (1..=41).collect();
    let time_limit = 120;
    let node_limit = 50_000_000;

    println!("=== 衝立df-pn 一括テスト ===\n");

    for &q in &questions {
        let path = sample_questions_dir().join(format!("{}.json", q));
        if !path.exists() {
            println!("問題{}: ファイルなし、スキップ", q);
            continue;
        }

        let pos = load_question(&path);
        let meta = MetaPosition::new(pos);

        let cancel = cancel_after(time_limit);
        let mut solver = TsuitateDfpnSolver::new(node_limit, cancel);

        let start = Instant::now();
        let result = solver.solve(&meta);
        let elapsed = start.elapsed();

        println!(
            "問題{}: result={:?}, nodes={}, time={:.3}s",
            q, result, solver.nodes_searched, elapsed.as_secs_f64(),
        );
    }
}

/// キャンセルテスト
#[test]
fn tsuitate_dfpn_cancelled() {
    let mut pos = Position::new();
    pos.set_piece(
        Square::new(1, 1),
        Piece::new(Color::Gote, PieceKind::King),
    );
    pos.sente_hand.add(PieceKind::Gold);
    pos.side_to_move = Color::Sente;
    let meta = MetaPosition::new(pos);

    let cancel = Arc::new(AtomicBool::new(true)); // 最初からキャンセル
    let mut solver = TsuitateDfpnSolver::new(1_000_000, cancel);
    let result = solver.solve(&meta);

    assert_eq!(
        result,
        TsuitateDfpnResult::Unknown,
        "キャンセル済みなら Unknown を返すはず"
    );
}

/// ノード上限テスト
#[test]
fn tsuitate_dfpn_node_limit() {
    let mut pos = Position::new();
    pos.set_piece(
        Square::new(1, 1),
        Piece::new(Color::Gote, PieceKind::King),
    );
    pos.set_piece(
        Square::new(2, 2),
        Piece::new(Color::Sente, PieceKind::Gold),
    );
    pos.sente_hand.add(PieceKind::Gold);
    pos.side_to_move = Color::Sente;
    let meta = MetaPosition::new(pos);

    let mut solver = TsuitateDfpnSolver::new(0, no_cancel()); // ノード上限0
    let result = solver.solve(&meta);

    assert_eq!(
        result,
        TsuitateDfpnResult::Unknown,
        "ノード上限0なら Unknown を返すはず"
    );
}

/// 単純な1手詰み（単一局面 = 通常詰将棋と同等）
#[test]
fn tsuitate_dfpn_simple_1te() {
    let mut pos = Position::new();
    pos.set_piece(
        Square::new(1, 1),
        Piece::new(Color::Gote, PieceKind::King),
    );
    pos.set_piece(
        Square::new(2, 2),
        Piece::new(Color::Sente, PieceKind::Gold),
    );
    pos.sente_hand.add(PieceKind::Gold);
    pos.side_to_move = Color::Sente;
    let meta = MetaPosition::new(pos);

    let mut solver = TsuitateDfpnSolver::new(1_000_000, no_cancel());
    let result = solver.solve(&meta);

    assert_eq!(result, TsuitateDfpnResult::Proven, "1手詰みが証明されるはず");

    // 証明木の抽出
    let tree = solver.extract_solution(&meta);
    assert!(tree.is_some(), "証明木が抽出できるはず");
    let tree = tree.unwrap();
    println!("1手詰み: nodes={}", solver.nodes_searched);
    print_solution_tree(&tree, 0);
    assert_eq!(tree.max_moves(), 1, "1手詰みの手数は1");
}

/// 詰まない局面（単一局面、駒なし）
#[test]
fn tsuitate_dfpn_no_checkmate() {
    let mut pos = Position::new();
    pos.set_piece(
        Square::new(5, 5),
        Piece::new(Color::Gote, PieceKind::King),
    );
    pos.side_to_move = Color::Sente;
    let meta = MetaPosition::new(pos);

    let mut solver = TsuitateDfpnSolver::new(1_000_000, no_cancel());
    let result = solver.solve(&meta);

    assert_eq!(
        result,
        TsuitateDfpnResult::Disproven,
        "先手に駒がないので詰まないはず"
    );
    println!("詰まない（駒なし）: nodes={}", solver.nodes_searched);
}

/// 問題1: solve_to_solution で手順木を取得
#[test]
#[ignore]
fn tsuitate_dfpn_question_01_solution() {
    let path = sample_questions_dir().join("1.json");
    let pos = load_question(&path);
    let meta = MetaPosition::new(pos);

    let cancel = cancel_after(60);
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);

    let start = Instant::now();
    let solution = solver.solve_to_solution(&meta, false);
    let elapsed = start.elapsed();

    println!("問題1: found={}, time={:.3}s", solution.found, elapsed.as_secs_f64());
    println!("message: {}", solution.message);

    assert!(solution.found, "問題1の解が見つかるはず");
    assert!(solution.tree.is_some(), "手順木が得られるはず");

    if let Some(tree) = &solution.tree {
        println!("\n=== 手順木 ===");
        print_solution_tree(tree, 0);
        println!("手数: {}", tree.max_moves());
    }
}

/// 全問の手順木抽出テスト
#[test]
#[ignore]
fn tsuitate_dfpn_solutions_batch() {
    let questions: Vec<u32> = (1..=41).collect();
    let time_limit = 120;
    let node_limit = 50_000_000;

    println!("=== 衝立df-pn 手順木抽出テスト ===\n");
    println!("{:<6} {:<10} {:<10} {:<10} {:<10}", "問題", "結果", "手数", "ノード", "時間(s)");
    println!("{}", "-".repeat(50));

    for &q in &questions {
        let path = sample_questions_dir().join(format!("{}.json", q));
        if !path.exists() {
            continue;
        }

        let pos = load_question(&path);
        let meta = MetaPosition::new(pos);

        let cancel = cancel_after(time_limit);
        let mut solver = TsuitateDfpnSolver::new(node_limit, cancel);

        let start = Instant::now();
        let solution = solver.solve_to_solution(&meta, false);
        let elapsed = start.elapsed();

        let moves = solution
            .tree
            .as_ref()
            .map(|t| t.max_moves())
            .unwrap_or(0);
        let result_str = if solution.found { "Proven" } else { "---" };

        println!(
            "{:<6} {:<10} {:<10} {:<10} {:<10.3}",
            q, result_str, moves, solver.nodes_searched, elapsed.as_secs_f64(),
        );

        if solution.found {
            assert!(
                solution.tree.is_some(),
                "問題{}: Proven なのに手順木がない",
                q
            );
        }
    }
}

/// 問題1: 余詰めチェック
#[test]
#[ignore]
fn tsuitate_dfpn_question_01_second_solution() {
    let path = sample_questions_dir().join("1.json");
    let pos = load_question(&path);
    let meta = MetaPosition::new(pos);

    let cancel = cancel_after(120);
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);

    let start = Instant::now();
    let solution = solver.solve_to_solution_with_second(&meta, false);
    let elapsed = start.elapsed();

    println!("問題1 余詰めチェック: time={:.3}s", elapsed.as_secs_f64());
    println!("message: {}", solution.message);

    assert!(solution.found, "問題1の解が見つかるはず");
    if let Some(tree) = &solution.tree {
        println!("\n=== 1つ目の解 ===");
        print_solution_tree(tree, 0);
    }
    if let Some(second) = &solution.second_tree {
        println!("\n=== 2つ目の解（余詰め）===");
        print_solution_tree(second, 0);
    } else {
        println!("余詰めなし");
    }
}

fn print_solution_tree(node: &SolutionNode, indent: usize) {
    let pad = "  ".repeat(indent);
    match node {
        SolutionNode::Checkmate { depth, .. } => {
            println!("{}詰み (depth={})", pad, depth);
        }
        SolutionNode::AttackMove { mv, branches, .. } => {
            println!("{}{}", pad, mv.notation);
            for branch in branches {
                println!("{}  [{:?}]", pad, branch.observation);
                print_solution_tree(&branch.continuation, indent + 2);
            }
        }
    }
}

fn yodume_questions_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("yodume_questions")
}

/// yodume_questions/2.json（▲２一飛打 → Captured(2一) → ▲２二金打 で3手詰め）:
/// - 無駄合い変形（▲１一飛打→NoCapture→...）は余詰めと判定しない
/// - 最終手の別手順（▲２二金打 に対する ▲２二銀打）は余詰めの対象外
///   （`SolutionNode::is_final_move` のノードは余詰め走査しない）ので、
///   余詰めなしと判定する
#[test]
#[ignore]
fn tsuitate_dfpn_yodume_question_02() {
    let path = yodume_questions_dir().join("2.json");
    let pos = load_question(&path);
    let meta = MetaPosition::new(pos);

    let cancel = cancel_after(120);
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);

    let start = Instant::now();
    let solution = solver.solve_to_solution_with_second(&meta, false);
    let elapsed = start.elapsed();

    println!("yodume問題2 余詰めチェック: time={:.3}s", elapsed.as_secs_f64());
    println!("message: {}", solution.message);

    assert!(solution.found, "解が見つかるはず");
    if let Some(tree) = &solution.tree {
        println!("\n=== 1つ目の解 ===");
        print_solution_tree(tree, 0);
    }
    if let Some(second) = &solution.second_tree {
        println!("\n=== 2つ目の解（余詰め）===");
        print_solution_tree(second, 0);
        panic!("最終手の別手順（▲２二銀打）や無駄合い変形は余詰めと判定しないはず");
    }
    assert!(
        solution.message.contains("余詰めなし"),
        "余詰めなしと判定されるはず: {}",
        solution.message
    );
}

/// 内部ORノードの余詰め検出が「盤上の駒の移動」でも働くこと（回帰テスト）。
///
/// find_inner_alt_recursive は解の手順木の MoveData から Move を復元して
/// apply_attack_move_split_fast に渡す。復元時に moved_piece_kind を落とすと、
/// Position::is_legal_move の盤上手の判定（generate_piece_moves の結果との
/// Move 比較）が全局面で外れ、legal_meta が空・illegal_meta が親メタそのものに
/// なる。その結果 Captured/NoCapture 分岐が走査されず、余詰めを静かに見逃して
/// 「完全作」を確定報告する（判定不能にすらならない）。
///
/// 打ちの手は復元しても一致するため、既存の yodume_questions/2.json
/// （▲２二銀打 vs ▲２二金打）では検出できない。ここでは内部の別手順に
/// 到達するまでの攻め手が盤上手である問題を使う。
/// どちらも軽い（合計 2 万ノード未満）ので #[ignore] は付けない。
#[test]
fn tsuitate_dfpn_inner_second_solution_after_board_move() {
    for (question, expected_depth) in [(68u32, 7u32), (92, 23)] {
        let path = sample_questions_dir().join(format!("{}.json", question));
        let pos = load_question(&path);
        let meta = MetaPosition::new(pos);

        let cancel = cancel_after(120);
        let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel);
        let solution = solver.solve_to_solution_with_second(&meta, false);

        assert!(solution.found, "問題{}の解が見つかるはず", question);
        let second = solution.second_tree.unwrap_or_else(|| {
            panic!(
                "問題{}の余詰めが検出されるべき（内部ORノードの走査が盤上手で止まっている）: {}",
                question, solution.message
            )
        });
        assert_eq!(
            second.max_moves(),
            expected_depth,
            "問題{}の余詰めの手数",
            question
        );
    }
}

// ============================================================================
// Issue #6: 攻め方が逆に詰まされる局面を詰みとして返していた
// ============================================================================

fn issue6_position() -> Position {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("issue6_attacker_mated.json");
    load_question(&path)
}

/// ▲6三金 → (NoCapture) → ▲5五歩打 → (Captured 5五) の情報集合には、
/// △同銀が4六の先手玉への逆王手になり先手玉が詰む局面が含まれる。
/// 攻め方の手番で手番側（＝攻め方）が詰んでいるのは攻め方の負けであって、
/// 玉方の詰みとして数えてはならない
#[test]
fn issue6_attacker_mated_is_not_checkmate() {
    let meta = MetaPosition::new(issue6_position());

    let gold_63 = Move::normal(Square::new(6, 2), Square::new(6, 3), false, PieceKind::Gold);
    let (legal, _) = meta.apply_attack_move_split(gold_63);
    let after_gold = legal
        .expand_defense_moves(gold_63)
        .into_iter()
        .find(|(obs, _)| *obs == Observation::NoCapture)
        .map(|(_, m)| m)
        .expect("▲6三金の NoCapture 分岐があるはず");

    let pawn_55 = Move::drop(Square::new(5, 5), PieceKind::Pawn);
    let (legal, _) = after_gold.apply_attack_move_split(pawn_55);
    let captured: Vec<MetaPosition> = legal
        .expand_defense_moves(pawn_55)
        .into_iter()
        .filter(|(obs, _)| matches!(obs, Observation::Captured { .. }))
        .map(|(_, m)| m)
        .collect();
    assert!(!captured.is_empty(), "▲5五歩打の Captured 分岐があるはず");

    let mut saw_attacker_mated = false;
    for branch in &captured {
        if branch.any_attacker_checkmated() {
            saw_attacker_mated = true;
            assert!(
                !branch.all_effectively_checkmate(),
                "攻め方が詰まされた情報集合を詰みとして扱ってはならない"
            );
            assert!(!branch.all_checkmate());
        }
    }
    assert!(saw_attacker_mated, "△同銀で先手玉が詰む局面が含まれるはず");
}

/// 同局面の最短解は奇数手で、どの攻め方手番の情報集合でも攻め方は詰まされていない
#[test]
fn issue6_solution_has_odd_depth_and_no_attacker_mate() {
    let meta = MetaPosition::new(issue6_position());
    let mut solver = TsuitateDfpnSolver::new(10_000_000, cancel_after(120));
    let solution = solver.solve_to_solution(&meta, true);
    assert!(solution.found, "{}", solution.message);
    let tree = solution.tree.expect("手順木があるはず");
    let depth = tree.max_moves();
    assert_eq!(depth % 2, 1, "詰将棋の手数は奇数のはず（got {}）", depth);
    assert_ne!(depth, 4);

    fn leaf_depths_are_odd(node: &SolutionNode) {
        match node {
            SolutionNode::Checkmate { depth, .. } => {
                assert_eq!(depth % 2, 1, "詰み上がりの手数は奇数のはず（got {}）", depth)
            }
            SolutionNode::AttackMove { branches, .. } => {
                for b in branches {
                    leaf_depths_are_odd(&b.continuation);
                }
            }
        }
    }
    leaf_depths_are_odd(&tree);
}

/// 攻め方の手番で攻め方の玉が詰んでいる単一局面は、詰みではなく不詰
#[test]
fn attacker_to_move_and_mated_is_disproven() {
    let mut pos = Position::new();
    // 先手玉 1九、後手の金 1八・2八 で先手玉は詰み（手番は先手）
    pos.set_piece(Square::new(1, 9), Piece::new(Color::Sente, PieceKind::King));
    pos.set_piece(Square::new(1, 8), Piece::new(Color::Gote, PieceKind::Gold));
    pos.set_piece(Square::new(2, 8), Piece::new(Color::Gote, PieceKind::Gold));
    pos.set_piece(Square::new(1, 7), Piece::new(Color::Gote, PieceKind::Pawn));
    // 後手玉 5一
    pos.set_piece(Square::new(5, 1), Piece::new(Color::Gote, PieceKind::King));
    pos.sente_hand.add(PieceKind::Gold);
    pos.side_to_move = Color::Sente;
    assert!(pos.is_checkmate(), "前提: 先手玉が詰んでいる");

    let meta = MetaPosition::new(pos);
    assert!(meta.any_attacker_checkmated());
    assert!(!meta.all_effectively_checkmate());
    assert!(!meta.all_checkmate());

    let mut solver = TsuitateDfpnSolver::new(1_000_000, no_cancel());
    assert_eq!(solver.solve(&meta), TsuitateDfpnResult::Disproven);
}
