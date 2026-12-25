# needs: django
from django.core.exceptions import ObjectDoesNotExist, ValidationError
from django.http import Http404, HttpRequest, HttpResponse


def clean_phone(value: str) -> str:
    try:
        number = int(value.replace(" ", ""))
    except ValueError as exc:
        raise ValidationError("Enter a phone number.", code="invalid") from exc
    return f"+{number}"


def clean_age(value: str) -> int:
    try:
        age = int(value)
    except ValueError: raise ValidationError("Enter a number.")  #~
    if age < 18:
        raise ValidationError("You have to be an adult.")
    return age


def profile(request: HttpRequest, load: "type[object]") -> HttpResponse:
    try:
        load()
    except ObjectDoesNotExist:
        raise Http404  #~
    return HttpResponse(request.path)
