import Script from 'next/script'

type Product = { name: string; description: string; price: number }

const toJsonLd = (product: Product) => ({
  '@context': 'https://schema.org',
  '@type': 'Product',
  name: product.name,
  description: product.description,
  offers: { '@type': 'Offer', price: product.price },
})

export function ProductSchema({ product }: { product: Product }) {
  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(toJsonLd(product)) }} //~
      />
      <Script id="chat" src="https://chat.example.com/widget.js" strategy="lazyOnload" />
    </>
  )
}

export function SafeProductSchema({ product }: { product: Product }) {
  const json = JSON.stringify(toJsonLd(product)).replace(/</g, '\\u003c')
  return <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: json }} />
}
