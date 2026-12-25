import { useState } from 'react'

type Comment = { id: string; author: string; html: string }

export function CommentThread({ comments }: { comments: Comment[] }) {
  const [open, setOpen] = useState(true)
  return (
    <section>
      <button onClick={() => setOpen(!open)}>{comments.length} comments</button>
      {open &&
        comments.map((comment) => (
          <article key={comment.id}>
            <h4>{comment.author}</h4>
            <div
              className="prose"
              dangerouslySetInnerHTML={{ __html: comment.html }} //~
            />
          </article>
        ))}
    </section>
  )
}
