import { useState, type ChangeEvent } from 'react';

interface Props {
  save: (content: ArrayBuffer, type: string) => Promise<void>;
}

export function AvatarUpload({ save }: Props) {
  const [preview, setPreview] = useState<string>();

  async function readFile(file: File): Promise<ArrayBuffer> {
    return file.arrayBuffer();
  }

  async function handleChange(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (!file) return;
    setPreview(URL.createObjectURL(file));
    await save(await readFile(file), file.type);
  }

  return (
    <label>
      {preview ? <img src={preview} alt="" /> : 'Choose a picture'}
      <input type="file" accept="image/*" onChange={handleChange} />
    </label>
  );
}
