import $ from 'jquery'

type Column = { key: string; title: string }

export function mountTable(selector: string, columns: Column[], rows: Record<string, string>[]) {
  const $table = $(selector).empty()
  for (const row of rows) {
    const $row = $('<tr>').appendTo($table)
    for (const column of columns) {
      $('<td>').text(row[column.key]).appendTo($row)
    }
  }
}

export function showNotice(message: string) {
  $('#notice').html(message).fadeIn() //~
}

export function mountFilter(selector: string, onFilter: (term: string) => void) {
  $(selector).html('<input type="search">').on('input', 'input', (event) => {
    onFilter(String($(event.target).val()))
  })
}
