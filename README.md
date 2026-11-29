# Gym Bro (GmyBro) — Home Bulk & Bodyweight Workout Tracker

แอปออกกำลังกายสาย **เพิ่มน้ำหนัก (Bulk)** และ **Bodyweight ที่บ้าน** แบบ **Offline-First PWA** คู่กับ **Rust (Axum + SQLx) Backend** และ **PostgreSQL**

ออกแบบมาให้เปิดจากหน้าจอมือถือใช้งานในห้องได้ทันที (0ms cold start) แม้เน็ตหลุดหรือ Backend บน Render Free Tier กำลังหลับอยู่ แล้วค่อยซิงก์ขึ้น Cloud เบื้องหลังเมื่อเชื่อมต่ออินเทอร์เน็ต

---

## Tech Stack

- **Frontend (PWA)**: Vite + Svelte 5 + TypeScript + Tailwind CSS v4 + `vite-plugin-pwa`
- **Backend**: Rust (`axum`, `sqlx`, `tokio`, `jsonwebtoken`, `subtle`)
- **Database**: PostgreSQL (แนะนำ [Neon](https://neon.tech) หรือ [Supabase](https://supabase.com) Free Tier)
- **Hosting**: Render Free Tier (`render.yaml` Blueprint: Static Site + Docker Web Service)

---

## ฟีเจอร์หลัก

1. **Active Workout Mode (โหมดเล่นจริงบนมือถือ)**
   - **Auto Today's Split**: เปิดแอปมาแสดงตารางตามวันอัตโนมัติ (จันทร์ Upper A / อังคาร Lower A / พุธ พัก / พฤหัส Upper B / ศุกร์ Lower B / เสาร์-อาทิตย์ พัก) พร้อมปุ่มสลับตารางชดเชย
   - **Previous Session Comparison**: โชว์สถิติรอบที่แล้วของแต่ละท่าเพื่อให้พยายามทำเพิ่มอย่างน้อย +1 ครั้ง
   - **Rest Timer**: นับถอยหลังอัตโนมัติหลังติ๊กจบเซต (ค่าเริ่มต้น 90 วิ, สลับ 1.5/2 นาที, `-15s/+15s`) พร้อมเสียง Web Audio API + สั่น
   - **Hold Timer**: ตัวนับถอยหลังสำหรับท่าค้างอย่าง Plank และ Wall Sit (45 วิ)
   - **3-Second Tempo Pacer**: ตัวนับจังหวะ `ลง 1 → ลง 2 → ลง 3 → ค้าง 1 → ดัน/ดึงขึ้น!` พร้อมเสียงติ๊กๆ และไฟแสดงจังหวะ
   - **Screen Wake Lock**: ป้องกันหน้าจอมือถือดับระหว่างเล่น
2. **Bodyweight Progression (Tier + ความล้า)**
   - เก็บระดับความยากของแต่ละท่าเป็น Tier (เช่น วิดพื้นวางเข่า → วิดพื้นปกติ → วิดพื้นสะพายเป้)
   - ประเมินความล้าหลังจบท่า (`ชิล` / `กำลังดี` / `หมดแรง`) — หากทำครบเป้าและกด `ชิล` 2 รอบติด แอปจะแนะนำให้อัปเกรด Tier หรือเพิ่มจำนวนครั้ง
3. **เช็กลิสต์สาย Bulk & Smart Bulk Calculator (Gemini AI)**
   - คำนวณเป้าแคลอรี่สาย Bulk (`Mifflin-St Jeor TDEE + Surplus`) และเป้าโปรตีนอัตโนมัติจากน้ำหนักล่าสุด
   - พิมพ์รายการอาหารที่กินให้ **Gemini AI** คำนวณแคลอรี่/โปรตีน/คาร์บ/ไขมัน พร้อมติ๊กเช็กลิสต์ให้อัตโนมัติ (เรียกผ่าน Rust Backend อย่างปลอดภัย หรือใส่ Key เฉพาะใน Browser localStorage ตอนใช้งานแบบ Frontend-only)
   - เช็กลิสต์รายวันแก้ไขได้ (ข้าว 3 มื้อ + ชงเกนเนอร์ `BAAM MASS SOY XXXXL` พร้อมตัวนับสกู๊ป + โปรตีนเสริม)
   - กราฟเส้นติดตามน้ำหนักตัวจาก 45 กก. สู่เป้าหมาย 50–55 กก. พร้อมคำนวณ **อัตราเพิ่มน้ำหนักเฉลี่ย (`กก./สัปดาห์`) + คาดการณ์จำนวนสัปดาห์ถึงเป้า (ETA)**
   - **Backpack Load Calculator** ในโหมดเล่นจริง ช่วยคำนวณน้ำหนักขวดน้ำ `600ml` / `1.5L` ในกระเป๋าเป้เป็น กก.
4. **Workout Heatmap 16 สัปดาห์**
   - ตารางสีเขียว 4 ระดับแบบ GitHub Contribution Graph + ตัวนับ Streak ต่อเนื่อง
5. **Single-User PIN Sync**
   - ใช้งานบนเครื่องได้ทันทีโดยไม่ต้องล็อกอิน และใส่ PIN เพื่อปลดล็อก JWT Token ซิงก์ข้อมูลกับ Rust API

---

## การรันพัฒนาในเครื่อง (Local Development)

### 1. Frontend (ใช้งาน Local-first ได้เลยทันที)
```bash
cd frontend
npm install
npm run dev
```
เปิดเบราว์เซอร์ที่ `http://localhost:5173` (สามารถกด **โหลด Demo 14 วัน** ในไอคอน Cloud มุมขวาบนเพื่อดูตัวอย่างกราฟและ Heatmap ได้ทันที)

### 2. Backend (Rust + PostgreSQL)
```bash
cd backend
cp .env.example .env
# แก้ DATABASE_URL, APP_PIN, JWT_SECRET ใน .env
cargo run
```
เมื่อรันครั้งแรก Backend จะรัน SQLx migrations (`backend/migrations/`) และ Seed ท่าออกกำลังกายทั้ง 16 ท่า + เช็กลิสต์สาย Bulk ให้อัตโนมัติ

---

## วิธี Deploy ฟรีบน Render (Zero Cost)

1. สมัครฐานข้อมูล PostgreSQL ฟรีที่ **Neon** (แนะนำเพราะฟรีตลอดชีพ ไม่หมดอายุหลัง 30 วันเหมือน Free Postgres ของ Render) แล้วคัดลอก `DATABASE_URL`
2. Push โค้ดขึ้น GitHub
3. เข้า **Render Dashboard → Blueprints → New Blueprint Instance** แล้วเลือก Repo นี้ (`render.yaml` จะสร้างทั้ง `gmybro-web` และ `gmybro-api` ให้อัตโนมัติ)
4. ใส่ Environment Variables:
   - ใน `gmybro-api`:
     - `DATABASE_URL` = Connection string จาก Neon
     - `APP_PIN` = รหัส PIN ของคุณ (เช่น `4599`)
     - `CORS_ORIGIN` = URL ของหน้าเว็บ (เช่น `https://gmybro-web.onrender.com`)
   - ใน `gmybro-web`:
     - `VITE_API_URL` = URL ของ Backend (เช่น `https://gmybro-api.onrender.com`)
5. เปิดหน้าเว็บผ่านมือถือ → กด **Add to Home Screen** เพื่อติดตั้งเป็น PWA → กดปุ่ม Cloud มุมขวาบนเพื่อใส่ PIN ซิงก์ครั้งแรก!
