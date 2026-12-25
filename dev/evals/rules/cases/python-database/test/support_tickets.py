# needs: django
from django.db import connection, models, transaction


class Ticket(models.Model):
    title = models.CharField(max_length=200)
    solved = models.BooleanField(default=False)

    class Meta:
        app_label = "support"

    def solve(self) -> None:
        self.solved = True
        self.save(update_fields=["solved"])  #~


def open_titles() -> list[str]:
    return list(Ticket.objects.filter(solved=False).values_list("title", flat=True))  #~


@transaction.atomic  #?
def solve_all() -> int:
    with connection.cursor() as cursor:  #?
        cursor.execute("LOCK TABLE support_ticket")  #~
    return Ticket.objects.filter(solved=False).update(solved=True)  #~


def shout(ticket: Ticket) -> str:
    return ticket.title.upper()
