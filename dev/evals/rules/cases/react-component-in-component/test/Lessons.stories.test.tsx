import { mount } from '@cypress/react'
import { useState } from 'react'
import { LessonPlayer } from './LessonPlayer'

describe('LessonPlayer', () => {
  it('goes to the next lesson when one ends', () => {
    const Page = () => {
      const [lesson, setLesson] = useState(1)
      const Title = () => <h1>Lesson {lesson}</h1>
      return (
        <>
          <Title />
          <LessonPlayer lesson={lesson} onEnd={() => setLesson(lesson + 1)} />
        </>
      )
    }
    mount(<Page />)
    cy.get('video').trigger('ended')
    cy.contains('Lesson 2')
  })
})
