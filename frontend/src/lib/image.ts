export interface CompressedImage {
  base64: string;
  mimeType: string;
  previewDataUrl: string;
}

/**
 * Resizes and compresses a food photo client-side (max 896px JPEG)
 * so mobile uploads stay fast (~100-200 KB) and fit comfortably in Render's 512MB RAM.
 */
export async function compressFoodImage(file: File, maxDim: number = 896): Promise<CompressedImage> {
  const dataUrl = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result ?? ''));
    reader.onerror = () => reject(new Error('ไม่สามารถอ่านไฟล์รูปภาพได้'));
    reader.readAsDataURL(file);
  });

  const img = await new Promise<HTMLImageElement>((resolve, reject) => {
    const el = new Image();
    el.onload = () => resolve(el);
    el.onerror = () => reject(new Error('ไฟล์รูปภาพไม่ถูกต้อง'));
    el.src = dataUrl;
  });

  let { width, height } = img;
  if (width > maxDim || height > maxDim) {
    if (width >= height) {
      height = Math.round((height / width) * maxDim);
      width = maxDim;
    } else {
      width = Math.round((width / height) * maxDim);
      height = maxDim;
    }
  }

  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  if (!ctx) throw new Error('เบราว์เซอร์ไม่รองรับการย่อรูปภาพ');

  ctx.drawImage(img, 0, 0, width, height);
  const mimeType = 'image/jpeg';
  const previewDataUrl = canvas.toDataURL(mimeType, 0.78);
  const base64 = previewDataUrl.split(',')[1] ?? '';
  if (!base64) throw new Error('แปลงรูปภาพไม่สำเร็จ');

  return { base64, mimeType, previewDataUrl };
}
