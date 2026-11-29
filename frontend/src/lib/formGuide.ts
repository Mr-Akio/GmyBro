import type { Exercise } from './types';

export interface FormGuide {
  cues: string[];
  mistake: string;
  youtubeQuery: string;
}

const EXACT_GUIDES: Record<string, FormGuide> = {
  pushups: {
    cues: [
      'วางมือห่างกว่าหัวไหล่เล็กน้อย หุบศอกทำมุม ~45° กับลำตัว (ไม่กาง 90°)',
      'เกร็งหน้าท้องและก้นให้ลำตัวตรงเป็นเส้นเดียวตั้งแต่หัวถึงส้นเท้า',
      'หย่อนอกลงช้าๆ นับ 1-2-3 จนเกือบแตะพื้น ค้าง 1 วิ แล้วดันขึ้นเต็มแรง'
    ],
    mistake: 'อย่าปล่อยให้เอวแอ่นหรือก้นโด่ง และอย่ากางศอกออกด้านข้างจนเจ็บไหล่',
    youtubeQuery: 'how to do proper push ups form tutorial'
  },
  pike_pushups: {
    cues: [
      'ตั้งสะโพกโด่งเป็นรูปตัว V กลับหัว กางมือระดับหัวไหล่',
      'โน้มตัวไปข้างหน้าให้ศีรษะลงด้านหน้ามือเป็นรูปสามเหลี่ยม (ไม่ใช่ลงระหว่างมือ)',
      'หย่อนตัวลงช้าๆ 3 วิ แล้วดันกลับขึ้นจนสุดแขน'
    ],
    mistake: 'อย่ากางศอกบานออกข้าง ให้กดศอกชี้ไปด้านหลังเล็กน้อย',
    youtubeQuery: 'how to do pike push ups proper form shoulders'
  },
  bench_dips: {
    cues: [
      'จับขอบเตียง/เก้าอี้มั่นคง ให้ก้นอยู่ใกล้ขอบเตียงตลอดการเคลื่อนไหว',
      'กดหัวไหล่ลงห่างจากหู บีบศอกชี้ไปด้านหลัง',
      'ย่อตัวลงช้า 3 วิ จนต้นแขนขนานพื้น แล้วดันขึ้นด้วยหลังแขน'
    ],
    mistake: 'อย่าย่อลึกเกินไปจนหัวไหล่ห่อมาข้างหน้า และอย่าให้ก้นยื่นห่างเตียงมากเกินไป',
    youtubeQuery: 'how to do bench dips proper form triceps'
  },
  plank: {
    cues: [
      'วางศอกตรงใต้หัวไหล่ มือประสานหรือวางขนานกัน',
      'ม้วนก้นเก็บเข้าเล็กน้อย + เกร็งหน้าท้องเหมือนกำลังจะโดนต่อยท้อง',
      'หายใจสม่ำเสมอ ไม่กลั้นหายใจตลอด 45 วินาที'
    ],
    mistake: 'อย่าปล่อยหลังล่างแอ่นหรือยกก้นสูงเกินแนวลำตัว',
    youtubeQuery: 'how to do proper plank form core'
  },
  squats: {
    cues: [
      'ยืนเท้ากว้างประมาณหัวไหล่ ปลายเท้าชี้ออกเล็กน้อย ~15-30°',
      'ดันสะโพกไปด้านหลังพร้อมงอเข่าตามแนวปลายเท้า ลงช้าๆ 3 วิ',
      'ดันพื้นขึ้นด้วยส้นเท้าและกลางเท้าจนสุดสะโพก'
    ],
    mistake: 'อย่าให้เข่าบิดหุบเข้าด้านใน และอย่าเปิดส้นเท้าลอยจากพื้น',
    youtubeQuery: 'how to do bodyweight squats proper form'
  },
  reverse_lunges: {
    cues: [
      'ก้าวขาข้างหนึ่งไปด้านหลังพอประมาณ ให้ส้นเท้าหลังยกขึ้น',
      'ทิ้งน้ำหนักส่วนใหญ่ที่ขาหน้า ย่อลงตรงๆ ช้า 3 วิ จนเข่าเกือบแตะพื้น',
      'ถีบส้นเท้าหน้าเพื่อดึงตัวกลับขึ้น'
    ],
    mistake: 'อย่าเดินเป็นเส้นตรงแคบเกินไปจนเสียการทรงตัว ให้เว้นระยะกว้างเท่าสะโพก',
    youtubeQuery: 'how to do reverse lunges proper form'
  },
  glute_bridges: {
    cues: [
      'นอนหงายชันเข่า วางเท้าห่างสะโพกพอดี กดส้นเท้าแน่น',
      'ยกสะโพกขึ้นจนหัวเข่า สะโพก และไหล่เป็นเส้นตรง แล้วบีบก้นค้าง 1-2 วิ',
      'หย่อนสะโพกลงช้าๆ โดยไม่กระแทกพื้น'
    ],
    mistake: 'อย่าแอ่นหลังล่างดันขึ้นแทนก้น ให้เก็บซี่โครงลงเล็กน้อยตอนบีบก้น',
    youtubeQuery: 'how to do glute bridge proper form'
  },
  calf_raises: {
    cues: [
      'เขย่งปลายเท้าขึ้นให้สูงสุดแล้วค้างจังหวะบน 1 วินาที',
      'ลดส้นเท้าลงช้าๆ 3 วิ ให้ยืดน่องสุดระยะ (ถ้ายืนบนขอบหนังสือจะได้ระยะเพิ่ม)',
      'คุมจังหวะนิ่ง ไม่เด้งขึ้น-ลงเร็ว'
    ],
    mistake: 'อย่าใช้แรงเหวี่ยงเด้งที่จุดล่างสุด ให้นิ่งค้างล่างครึ่งวินาทีก่อนดันขึ้น',
    youtubeQuery: 'how to do standing calf raises proper form'
  },
  doorframe_rows: {
    cues: [
      'จับขอบประตูแน่น วางเท้าชิดขอบประตูแล้วเอนตัวไปด้านหลัง',
      'เปิดอก บีบสะบักเข้าหากันก่อน แล้วดึงอกเข้าหาขอบประตู',
      'ผ่อนตัวกลับช้าๆ 3 วิ จนแขนตึงสุด'
    ],
    mistake: 'อย่าใช้แรงแขนดึงอย่างเดียวหรือห่อไหล่ขึ้นหาหู ให้โฟกัสบีบสะบักหลัง',
    youtubeQuery: 'doorframe row bodyweight back exercise form'
  },
  towel_lat_pulldown: {
    cues: [
      'นอนคว่ำ ยกอกลอยเล็กน้อย จับผ้าขนหนูให้ตึงตลอดเวลา (เหมือนพยายามฉีกผ้า)',
      'ดึงผ้าเข้าหาอกส่วนบนพร้อมบีบสะบักลงและเข้าหากัน ค้าง 1-2 วิ',
      'เหยียดแขนกลับไปด้านหน้าช้าๆ โดยยังเกร็งหลังอยู่'
    ],
    mistake: 'อย่าปล่อยผ้าหย่อนและอย่าเกร็งคอด้านหลังมากเกินไป ตามองพื้นตรงหน้า',
    youtubeQuery: 'prone towel lat pulldown home back exercise'
  },
  diamond_pushups: {
    cues: [
      'วางมือชิดกันให้นิ้วชี้และนิ้วโป้งแตะเป็นรูปเพชรใต้กลางอก',
      'หนีบศอกชิดลำตัวตลอดจังหวะลงช้า 3 วิ',
      'ดันขึ้นเต็มแรงโดยโฟกัสที่หลังแขนและอกด้านใน'
    ],
    mistake: 'ถ้ารู้สึกตึงข้อมือมาก ให้กางมือออกกว้างขึ้นเล็กน้อยหรือวางเข่าก่อน',
    youtubeQuery: 'how to do diamond push ups proper form'
  },
  backpack_bicep_curls: {
    cues: [
      'ล็อกข้อศอกแนบข้างลำตัว ไม่ขยับศอกไปหน้า-หลัง',
      'พับแขนยกกระเป๋าเป้ขึ้นจนสุด บีบหน้าแขน 1 วิ',
      'ลดกระเป๋าเป้ลงช้าๆ นับ 1-2-3 ต้านแรงโน้มถ่วง'
    ],
    mistake: 'อย่าโยกตัวหรือเหวี่ยงหลังล่างช่วยยก ให้คุมด้วยหน้าแขนล้วนๆ',
    youtubeQuery: 'backpack bicep curls home workout form'
  },
  bulgarian_split_squats: {
    cues: [
      'วางหลังเท้าข้างหนึ่งบนขอบเตียง/เก้าอี้ โน้มตัวไปด้านหน้าเล็กน้อย',
      'ย่อขาหน้าลงช้าๆ 3 วิ ให้เข่าหน้าไปตามแนวปลายเท้า',
      'ถีบส้นเท้าหน้าดันตัวขึ้นเต็มแรง'
    ],
    mistake: 'อย่ายืนเท้าหน้าใกล้เตียงเกินไปจนส้นเท้าลอย และอย่าให้เข่าหุบเข้าใน',
    youtubeQuery: 'how to do bulgarian split squat proper form'
  },
  single_leg_glute_bridge: {
    cues: [
      'ชันขาข้างหนึ่งมั่นคง อีกข้างยกเหยียดหรือพับเข่าไว้',
      'ดันส้นเท้าที่พื้นยกสะโพกขึ้นให้ระดับสะโพกซ้าย-ขวาเสมอกัน บีบค้าง 1 วิ',
      'ลดสะโพกลงช้าๆ ควบคุมไม่ให้ตัวเอียง'
    ],
    mistake: 'อย่าบิดสะโพกเอียงข้าง และอย่าดันด้วยหลังล่าง',
    youtubeQuery: 'how to do single leg glute bridge form'
  },
  wall_sit: {
    cues: [
      'แนบหลังทั้งหมดติดกำแพง เลื่อนตัวลงจนเข่างอ ~90 องศา',
      'วางเท้าห่างกำแพงพอดี ให้หัวเข่าอยู่เหนือข้อเท้า (ไม่เลยปลายเท้ามาก)',
      'วางมือข้างตัวหรือบนอก ไม่เอามือค้ำหน้าขา'
    ],
    mistake: 'อย่าเอามือกดหน้าขาช่วยพยุง และอย่าให้เข่าบีบเข้าหากัน',
    youtubeQuery: 'how to do wall sit proper form'
  },
  lying_leg_raises: {
    cues: [
      'นอนหงาย กดหลังล่างให้แนบสนิทกับพื้นตลอดเวลา (เอามือสอดใต้สะโพกช่วยได้)',
      'ยกขาตรงขึ้นจนตั้งฉาก แล้วค่อยๆ ลดขาลงช้า 3 วิ',
      'หยุดก่อนส้นเท้าแตะพื้นเล็กน้อยเพื่อรักษาแรงตึงหน้าท้องล่าง'
    ],
    mistake: 'ถ้ารู้สึกปวดหลังล่างเพราะหลังแอ่นลอยจากพื้น ให้งอเข่าเล็กน้อยก่อน',
    youtubeQuery: 'how to do lying leg raises proper form'
  }
};

export function getFormGuide(ex: Exercise): FormGuide {
  const direct = EXACT_GUIDES[ex.id];
  if (direct) return direct;

  const searchName = `${ex.name_en} exercise proper form tutorial`;
  const lower = ex.name_en.toLowerCase();

  if (lower.includes('press') || lower.includes('push')) {
    return {
      cues: [
        'จัดแนวข้อมือและข้อศอกให้มั่นคง กางศอก ~45° ไม่กาง 90°',
        'ควบคุมจังหวะลงช้าๆ 2-3 วินาที เกร็งแกนกลางลำตัวตลอดเซต',
        'ดันออกแรงเต็มที่โดยไม่ล็อกข้อต่อแรงเกินไป'
      ],
      mistake: 'อย่าใช้แรงเหวี่ยงหรือเด้งช่วงล่างสุด และอย่าห่อหัวไหล่ขึ้น',
      youtubeQuery: searchName
    };
  }

  if (lower.includes('row') || lower.includes('pull') || lower.includes('lat')) {
    return {
      cues: [
        'เปิดอก กดหัวไหล่ลงห่างจากหู และเริ่มดึงด้วยการบีบสะบัก',
        'ค้างจุดที่หดตัวสุด 1 วินาที เพื่อโดนกล้ามหลังเต็มๆ',
        'ผ่อนแรงกลับช้าๆ 2-3 วินาทีจนสุดระยะ'
      ],
      mistake: 'อย่าห่อไหล่หรือใช้หลังล่างกระชากช่วยดึง',
      youtubeQuery: searchName
    };
  }

  if (lower.includes('squat') || lower.includes('lunge') || lower.includes('leg')) {
    return {
      cues: [
        'วางเท้าเต็มฝ่าเท้า ดันเข่าออกตามแนวปลายเท้า ไม่หุบเข้าใน',
        'คุมจังหวะลงช้าๆ 3 วินาที แล้วถีบพื้นขึ้นด้วยส้นเท้าและกลางเท้า',
        'รักษาลำตัวและหลังตรงตลอดการเคลื่อนไหว'
      ],
      mistake: 'อย่าปล่อยให้เข่าพับเข้าด้านในหรือส้นเท้าลอยจากพื้น',
      youtubeQuery: searchName
    };
  }

  return {
    cues: [
      'คุมจังหวะผ่อนแรงช้าๆ 2-3 วินาที แล้วออกแรงดัน/ดึงให้เต็มช่วงการเคลื่อนไหว',
      'เกร็งกล้ามเนื้อเป้าหมายตลอดเซต ไม่ใช้แรงเหวี่ยงจากส่วนอื่น',
      'หายใจออกตอนออกแรง และหายใจเข้าตอนผ่อนแรง'
    ],
    mistake: 'อย่ารีบทำเร็วจนเสียฟอร์ม หรือใช้น้ำหนัก/ความยากเกินที่คุมได้',
    youtubeQuery: searchName
  };
}

export function buildYoutubeSearchUrl(ex: Exercise, shorts: boolean = false): string {
  const guide = getFormGuide(ex);
  const tier = ex.tiers[ex.current_tier_index] ?? '';
  const suffix = shorts ? ' #shorts' : '';
  const query = `${guide.youtubeQuery}${tier ? '' : ''}${suffix}`.trim();
  return `https://www.youtube.com/results?search_query=${encodeURIComponent(query)}`;
}

/**
 * Extracts an embeddable YouTube URL if the user saved a direct YouTube link on the exercise.
 */
export function toYoutubeEmbedUrl(rawUrl?: string): string | null {
  if (!rawUrl) return null;
  const trimmed = rawUrl.trim();
  if (!trimmed) return null;
  try {
    const u = new URL(trimmed);
    let videoId = '';
    if (u.hostname.includes('youtu.be')) {
      videoId = u.pathname.replace(/^\//, '').split('/')[0] ?? '';
    } else if (u.hostname.includes('youtube.com')) {
      if (u.pathname.startsWith('/shorts/')) {
        videoId = u.pathname.split('/')[2] ?? '';
      } else if (u.pathname.startsWith('/embed/')) {
        videoId = u.pathname.split('/')[2] ?? '';
      } else {
        videoId = u.searchParams.get('v') ?? '';
      }
    }
    if (!videoId) return null;
    return `https://www.youtube-nocookie.com/embed/${encodeURIComponent(videoId)}`;
  } catch {
    return null;
  }
}
