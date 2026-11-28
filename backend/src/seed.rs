use serde_json::json;
use sqlx::PgPool;

pub async fn ensure_seeded(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO app_settings (id, start_weight, target_weight_min, target_weight_max, default_rest_seconds)
        VALUES (1, 45.0, 50.0, 55.0, 90)
        ON CONFLICT (id) DO NOTHING
        "#,
    )
    .execute(pool)
    .await?;

    let (exercise_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM exercises")
        .fetch_one(pool)
        .await?;

    if exercise_count == 0 {
        let default_exercises = default_exercises_data();
        for ex in default_exercises {
            sqlx::query(
                r#"
                INSERT INTO exercises (
                    id, split_key, sort_order, name_en, name_th, muscle_group,
                    metric_type, per_side, target_sets, target_min, target_max,
                    tiers, current_tier_index, notes
                )
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14)
                ON CONFLICT (id) DO NOTHING
                "#,
            )
            .bind(ex.id)
            .bind(ex.split_key)
            .bind(ex.sort_order)
            .bind(ex.name_en)
            .bind(ex.name_th)
            .bind(ex.muscle_group)
            .bind(ex.metric_type)
            .bind(ex.per_side)
            .bind(ex.target_sets)
            .bind(ex.target_min)
            .bind(ex.target_max)
            .bind(json!(ex.tiers))
            .bind(ex.current_tier_index)
            .bind(ex.notes)
            .execute(pool)
            .await?;
        }
    }

    let (checklist_count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM nutrition_checklist_items")
            .fetch_one(pool)
            .await?;

    if checklist_count == 0 {
        let items = [
            ("meal_breakfast", "กินข้าวเช้า", "boolean", 1),
            ("meal_lunch", "กินข้าวเที่ยง", "boolean", 2),
            ("meal_dinner", "กินข้าวเย็น", "boolean", 3),
            ("gainer", "ชงเกนเนอร์ (BAAM MASS SOY XXXXL)", "scoops", 4),
        ];

        for (id, label, item_type, order) in items {
            sqlx::query(
                r#"
                INSERT INTO nutrition_checklist_items (id, label, item_type, sort_order, active)
                VALUES ($1, $2, $3, $4, TRUE)
                ON CONFLICT (id) DO NOTHING
                "#,
            )
            .bind(id)
            .bind(label)
            .bind(item_type)
            .bind(order)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}

struct SeedExercise {
    id: &'static str,
    split_key: &'static str,
    sort_order: i32,
    name_en: &'static str,
    name_th: &'static str,
    muscle_group: &'static str,
    metric_type: &'static str,
    per_side: bool,
    target_sets: i32,
    target_min: i32,
    target_max: i32,
    tiers: &'static [&'static str],
    current_tier_index: i32,
    notes: &'static str,
}

fn default_exercises_data() -> Vec<SeedExercise> {
    vec![
        // Upper A
        SeedExercise {
            id: "pushups",
            split_key: "upper_a",
            sort_order: 1,
            name_en: "Push-ups",
            name_th: "วิดพื้น",
            muscle_group: "อก, ไหล่, หลังแขน",
            metric_type: "reps",
            per_side: false,
            target_sets: 4,
            target_min: 8,
            target_max: 12,
            tiers: &[
                "วิดพื้นวางเข่า (Knee Push-ups)",
                "วิดพื้นปกติ (Push-ups)",
                "วิดพื้นสะพายเป้ (Backpack Push-ups)",
            ],
            current_tier_index: 1,
            notes: "ลงช้า 3 วิ ดันขึ้นเต็มแรง ถ้ายากไปวางเข่าแตะพื้นก่อน",
        },
        SeedExercise {
            id: "pike_pushups",
            split_key: "upper_a",
            sort_order: 2,
            name_en: "Pike Push-ups",
            name_th: "วิดพื้นโด่งสะโพกทรงตัว V",
            muscle_group: "หัวไหล่",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 6,
            target_max: 10,
            tiers: &[
                "Incline Pike Push-ups (มือวางบนเตียง)",
                "Pike Push-ups (พื้นราบ)",
                "Elevated Pike Push-ups (เท้าพาดเตียง)",
            ],
            current_tier_index: 1,
            notes: "เน้นหัวไหล่ หย่อนศีรษะลงช้าๆ 3 วิ",
        },
        SeedExercise {
            id: "bench_dips",
            split_key: "upper_a",
            sort_order: 3,
            name_en: "Bench Dips",
            name_th: "วางมือขอบเตียง แล้วย่อตัวขึ้น-ลง",
            muscle_group: "หลังแขน",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 10,
            target_max: 12,
            tiers: &[
                "Bench Dips (งอเข่า)",
                "Bench Dips (ขาเหยียดตรง)",
                "Bench Dips (วางเป้บนตัก)",
            ],
            current_tier_index: 0,
            notes: "เน้นหลังแขน กดศอกไปด้านหลังไม่กางออก",
        },
        SeedExercise {
            id: "plank",
            split_key: "upper_a",
            sort_order: 4,
            name_en: "Plank",
            name_th: "แพลงก์",
            muscle_group: "แกนกลางลำตัว",
            metric_type: "hold_seconds",
            per_side: false,
            target_sets: 3,
            target_min: 45,
            target_max: 45,
            tiers: &[
                "Plank วางเข่า (30-45 วิ)",
                "Plank ปกติ (45 วิ)",
                "Plank สะพายเป้ / แตะไหล่สลับ",
            ],
            current_tier_index: 1,
            notes: "เกร็งท้องและก้น ไม่ให้หลังแอ่น",
        },
        // Lower A
        SeedExercise {
            id: "squats",
            split_key: "lower_a",
            sort_order: 1,
            name_en: "Squats",
            name_th: "สควอท",
            muscle_group: "ต้นขา, ก้น",
            metric_type: "reps",
            per_side: false,
            target_sets: 4,
            target_min: 15,
            target_max: 15,
            tiers: &[
                "Box Squats (แตะขอบเตียง)",
                "Bodyweight Squats (ลงช้า 3 วิ)",
                "Backpack Squats (สะพายเป้ใส่ขวดน้ำ)",
            ],
            current_tier_index: 1,
            notes: "ลงช้าๆ 3 วิ ดันขึ้นเร็ว",
        },
        SeedExercise {
            id: "reverse_lunges",
            split_key: "lower_a",
            sort_order: 2,
            name_en: "Reverse Lunges",
            name_th: "ก้าวขาไปหลังแล้วย่อ",
            muscle_group: "ต้นขา, ก้น",
            metric_type: "reps",
            per_side: true,
            target_sets: 3,
            target_min: 10,
            target_max: 10,
            tiers: &[
                "Reverse Lunges (จับกำแพงช่วยทรงตัว)",
                "Reverse Lunges ปกติ",
                "Backpack Reverse Lunges",
            ],
            current_tier_index: 1,
            notes: "นับ 10 ครั้งต่อข้าง ลงช้า 3 วิ",
        },
        SeedExercise {
            id: "glute_bridges",
            split_key: "lower_a",
            sort_order: 3,
            name_en: "Glute Bridges",
            name_th: "นอนหงายชันเข่า ยกสะโพก",
            muscle_group: "ก้น, ต้นขาหลัง",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 15,
            target_max: 15,
            tiers: &[
                "Glute Bridges ปกติ",
                "Glute Bridges (บีบก้นค้าง 1-2 วิ)",
                "Weighted Glute Bridges (วางเป้บนสะโพก)",
            ],
            current_tier_index: 1,
            notes: "บีบก้นค้างไว้ 1 วิ ด้านบนทุกครั้ง",
        },
        SeedExercise {
            id: "calf_raises",
            split_key: "lower_a",
            sort_order: 4,
            name_en: "Calf Raises",
            name_th: "ยืนเขย่งปลายเท้า",
            muscle_group: "น่อง",
            metric_type: "reps",
            per_side: false,
            target_sets: 4,
            target_min: 20,
            target_max: 20,
            tiers: &[
                "Two-Leg Calf Raises (พื้นราบ)",
                "Elevated Calf Raises (เหยียบขอบหนังสือ/ขั้นบันได)",
                "Single-Leg Calf Raises",
            ],
            current_tier_index: 0,
            notes: "ขึ้นสุด-ลงสุด ไม่เด้งเร็วเกินไป",
        },
        // Upper B
        SeedExercise {
            id: "doorframe_rows",
            split_key: "upper_b",
            sort_order: 1,
            name_en: "Doorframe Rows",
            name_th: "ยืนจับขอบประตู เอนตัวแล้วดึงอกเข้า",
            muscle_group: "หลัง, หน้าแขน",
            metric_type: "reps",
            per_side: false,
            target_sets: 4,
            target_min: 12,
            target_max: 15,
            tiers: &[
                "Doorframe Rows (ยืนตรงเอนน้อย)",
                "Doorframe Rows (เอนตัวลึก)",
                "Single-Arm Doorframe Rows",
            ],
            current_tier_index: 1,
            notes: "ค่อยๆ ดึงและผ่อนตัวช้าๆ 3 วิ จะโดนกล้ามหลังเต็มๆ",
        },
        SeedExercise {
            id: "towel_lat_pulldown",
            split_key: "upper_b",
            sort_order: 2,
            name_en: "Towel Lat Pulldown",
            name_th: "นอนคว่ำ จับผ้าขนหนูตึงๆ ดึงเข้าหาอก",
            muscle_group: "หลังปีก, สะบัก",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 12,
            target_max: 15,
            tiers: &[
                "Towel Lat Pulldown ปกติ",
                "Towel Lat Pulldown (บีบสะบักค้าง 2 วิ)",
                "Superman Towel Pulldown",
            ],
            current_tier_index: 0,
            notes: "ดึงผ้าให้ตึงตลอดเวลา บีบสะบักเข้าหากัน",
        },
        SeedExercise {
            id: "diamond_pushups",
            split_key: "upper_b",
            sort_order: 3,
            name_en: "Diamond Push-ups",
            name_th: "วิดพื้นมือชิดรูปเพชร",
            muscle_group: "หลังแขน, อกใน",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 6,
            target_max: 10,
            tiers: &[
                "Diamond Push-ups วางเข่า",
                "Diamond Push-ups ปกติ",
                "Diamond Push-ups สะพายเป้",
            ],
            current_tier_index: 0,
            notes: "วางเข่าได้ถ้ายังไม่ไหว เน้นลงช้า 3 วิ",
        },
        SeedExercise {
            id: "backpack_bicep_curls",
            split_key: "upper_b",
            sort_order: 4,
            name_en: "Backpack Bicep Curls",
            name_th: "เอาขวดน้ำใส่กระเป๋าเป้ แล้วยืนพับแขนยก",
            muscle_group: "หน้าแขน",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 12,
            target_max: 12,
            tiers: &[
                "Backpack Curls (ขวดน้ำ 2-3 ขวด)",
                "Backpack Curls (เพิ่มขวดน้ำ 4-5 ขวด)",
                "Backpack Hammer / Slow 3s Curls",
            ],
            current_tier_index: 0,
            notes: "ล็อกข้อศอกแนบลำตัว ไม่เหวี่ยงตัวช่วย",
        },
        // Lower B
        SeedExercise {
            id: "bulgarian_split_squats",
            split_key: "lower_b",
            sort_order: 1,
            name_en: "Bulgarian Split Squats",
            name_th: "พาดหลังเท้าบนขอบเตียง แล้วย่อขาหน้า",
            muscle_group: "หน้าขา, ก้น",
            metric_type: "reps",
            per_side: true,
            target_sets: 3,
            target_min: 8,
            target_max: 10,
            tiers: &[
                "Split Squats พื้นราบ",
                "Bulgarian Split Squats (พาดขอบเตียง)",
                "Backpack Bulgarian Split Squats",
            ],
            current_tier_index: 1,
            notes: "โดนหน้าขากับก้นหนักมาก ลงช้า 3 วิ ต่อข้าง",
        },
        SeedExercise {
            id: "single_leg_glute_bridge",
            split_key: "lower_b",
            sort_order: 2,
            name_en: "Single-Leg Glute Bridge",
            name_th: "นอนหงายยกสะโพกทีละข้าง",
            muscle_group: "ก้น, ต้นขาหลัง",
            metric_type: "reps",
            per_side: true,
            target_sets: 3,
            target_min: 10,
            target_max: 10,
            tiers: &[
                "Glute Bridge สองขา",
                "Single-Leg Glute Bridge",
                "Elevated Single-Leg Glute Bridge",
            ],
            current_tier_index: 1,
            notes: "บีบก้นค้างด้านบน 1 วิ ต่อข้าง",
        },
        SeedExercise {
            id: "wall_sit",
            split_key: "lower_b",
            sort_order: 3,
            name_en: "Wall Sit",
            name_th: "พิงกำแพงนั่งยองเข่า 90 องศา",
            muscle_group: "หน้าขา",
            metric_type: "hold_seconds",
            per_side: false,
            target_sets: 3,
            target_min: 45,
            target_max: 45,
            tiers: &[
                "Wall Sit (30 วิ)",
                "Wall Sit (45 วิ)",
                "Wall Sit (60 วิ / วางเป้บนตัก)",
            ],
            current_tier_index: 1,
            notes: "หลังแนบกำแพง เข่าทำมุม 90 องศา",
        },
        SeedExercise {
            id: "lying_leg_raises",
            split_key: "lower_b",
            sort_order: 4,
            name_en: "Lying Leg Raises",
            name_th: "นอนหงายยกขาตรงขึ้น-ลง",
            muscle_group: "หน้าท้องล่าง",
            metric_type: "reps",
            per_side: false,
            target_sets: 3,
            target_min: 12,
            target_max: 12,
            tiers: &[
                "Lying Knee Raises (งอเข่า)",
                "Lying Leg Raises (ขาตรง)",
                "Slow 3s Negative Leg Raises",
            ],
            current_tier_index: 1,
            notes: "กดหลังล่างติดพื้น ลดขาลงช้าๆ 3 วิ ไม่ให้ส้นเท้ากระแทกพื้น",
        },
    ]
}
