import styled from 'styled-components'
import { useTheme } from '../theme'

type Recipe = { title: string; minutes: number; photo: string }

const Photo = styled.img`
  width: 100%;
  border-radius: 8px;
`

export function RecipeCard({ recipe, featured }: { recipe: Recipe; featured?: boolean }) {
  const theme = useTheme()

  const Frame = styled.article` //~
    padding: ${featured ? 24 : 12}px;
    background: ${theme.surface};
  `

  return (
    <Frame>
      <Photo src={recipe.photo} alt="" />
      <h3>{recipe.title}</h3>
      <span>{recipe.minutes} min</span>
    </Frame>
  )
}
