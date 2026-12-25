import { notFound } from 'next/navigation'
import { Suspense } from 'react'
import { ReadingProgress } from './ReadingProgress'

type Article = { slug: string; title: string; paragraphs: string[] }

async function getArticle(slug: string): Promise<Article | null> {
  const response = await fetch(`${process.env.CMS_URL}/articles/${slug}`, { next: { revalidate: 300 } })
  return response.ok ? response.json() : null
}

export default async function ArticlePage({ params }: { params: Promise<{ slug: string }> }) {
  const article = await getArticle((await params).slug)
  if (!article) notFound()
  return (
    <article>
      <h1>{article.title}</h1>
      <Suspense>
        <ReadingProgress sections={article.paragraphs.length} />
      </Suspense>
      {article.paragraphs.map((text, i) => (
        <p key={i}>{text}</p>
      ))}
    </article>
  )
}
