import ExcelJS from 'exceljs';
import sharp from 'sharp';

export interface Line {
  text: string;
  cents: number;
}

function build(lines: Line[]): ExcelJS.Workbook {
  const workbook = new ExcelJS.Workbook();
  const sheet = workbook.addWorksheet('Invoice');
  sheet.columns = [
    { header: 'Text', key: 'text', width: 40 },
    { header: 'Amount', key: 'cents' },
  ];
  sheet.addRows(lines);
  return workbook;
}

export const toBuffer = (lines: Line[]) => build(lines).xlsx.writeBuffer();

export async function toFile(lines: Line[], file: string): Promise<void> {
  await build(lines).xlsx.writeFile(file); //~
}

export const logo = (image: Uint8Array) => sharp(image).resize(200).png().toBuffer();

export const saveLogo = (image: Uint8Array, file: string) => sharp(image).resize(200).toFile(file); //~
