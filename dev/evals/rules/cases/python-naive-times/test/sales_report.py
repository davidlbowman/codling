# needs: pandas
import pandas as pd


def daily(sales: pd.DataFrame) -> pd.Series:
    stamps = pd.to_datetime(sales["sold_at"])  #?
    return sales.groupby(stamps.dt.date)["amount"].sum()


def recent(sales: pd.DataFrame, days: int) -> pd.DataFrame:
    since = pd.Timestamp.now() - pd.Timedelta(days=days)  #~
    return sales[sales["sold_at"] >= since]


def until_now(sales: pd.DataFrame) -> pd.DataFrame:
    return sales[sales["sold_at"] <= pd.Timestamp.now(tz="UTC")]


def quarter() -> pd.DatetimeIndex:
    return pd.date_range("2025-01-01", periods=90, freq="D", tz="Europe/Paris")


def launch() -> pd.Timestamp:
    return pd.Timestamp("2025-02-03 09:00")  #~
