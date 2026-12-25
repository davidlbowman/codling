import { useEffect, useRef, useState } from 'react'
import { drawCrop, type Box } from './draw'
import { useObjectUrl } from './useObjectUrl'

export function ImageCropper({ file, onCropped }: { file: File; onCropped(png: Blob): void }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const [image, setImage] = useState<HTMLImageElement>()
  const [box, setBox] = useState<Box>({ x: 0, y: 0, size: 100 })
  const url = useObjectUrl(file)

  useEffect(() => {
    const next = new Image()
    next.onload = () => setImage(next)
    next.src = url
  }, [url])

  useEffect(() => { //~
    if (image) setBox({ x: 0, y: 0, size: Math.min(image.width, image.height) })
  }, [image])

  useEffect(() => { //~
    if (!image || !canvas.current) return
    drawCrop(canvas.current, image, box)
    canvas.current.toBlob((png) => png && onCropped(png))
  }, [image, box, onCropped])

  return <canvas ref={canvas} onClick={(e) => setBox({ ...box, x: e.clientX, y: e.clientY })} />
}
