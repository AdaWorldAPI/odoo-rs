"""Which module of stdnum checks the numbers of a country. By scripts/oracle/export_numbers.py."""
from stdnum.ad import nrt as adnrt
from stdnum.al import nipt as alnipt
from stdnum.ar import cuit as arcuit
from stdnum.at import uid as atuid
from stdnum.au import abn as auabn
from stdnum.be import vat as bevat
from stdnum.bg import vat as bgvat
from stdnum.br import cnpj as brcnpj
from stdnum.br import cpf as brcpf
from stdnum.by import unp as byunp
from stdnum.ca import bn as cabn
from stdnum.ch import vat as chvat
from stdnum.cl import rut as clrut
from stdnum.cn import uscc as cnuscc
from stdnum.co import nit as conit
from stdnum.cr import cpj as crcpj
from stdnum.cy import vat as cyvat
from stdnum.cz import dic as czdic
from stdnum.de import stnr as destnr
from stdnum.de import vat as devat
from stdnum.dk import cvr as dkcvr
from stdnum.do import cedula as docedula
from stdnum.do import rnc as dornc
from stdnum.dz import nif as dznif
from stdnum.ec import ruc as ecruc
from stdnum.ee import kmkr as eekmkr
from stdnum.eg import tn as egtn
from stdnum.es import nif as esnif
from stdnum.fi import alv as fialv
from stdnum.fo import vn as fovn
from stdnum.fr import tva as frtva
from stdnum.gb import vat as gbvat
from stdnum.gh import tin as ghtin
from stdnum.gn import nifp as gnnifp
from stdnum.gr import vat as grvat
from stdnum.gt import nit as gtnit
from stdnum.hr import oib as hroib
from stdnum.hu import anum as huanum
from stdnum.id import npwp as idnpwp
from stdnum.ie import vat as ievat
from stdnum.il import hp as ilhp
from stdnum.il import idnr as ilidnr
from stdnum.in_ import gstin as ingstin
from stdnum.is_ import vsk as isvsk
from stdnum.it import iva as itiva
from stdnum.jp import cn as jpcn
from stdnum.ke import pin as kepin
from stdnum.kr import brn as krbrn
from stdnum.lt import pvm as ltpvm
from stdnum.lu import tva as lutva
from stdnum.lv import pvn as lvpvn
from stdnum.ma import ice as maice
from stdnum.mc import tva as mctva
from stdnum.me import pib as mepib
from stdnum.mk import edb as mkedb
from stdnum.mt import vat as mtvat
from stdnum.mx import rfc as mxrfc
from stdnum.nl import btw as nlbtw
from stdnum.no import mva as nomva
from stdnum.nz import ird as nzird
from stdnum.pe import ruc as peruc
from stdnum.pl import nip as plnip
from stdnum.pt import nif as ptnif
from stdnum.py import ruc as pyruc
from stdnum.ro import cf as rocf
from stdnum.rs import pib as rspib
from stdnum.ru import inn as ruinn
from stdnum.se import vat as sevat
from stdnum.sg import uen as sguen
from stdnum.si import ddv as siddv
from stdnum.sk import dph as skdph
from stdnum.sm import coe as smcoe
from stdnum.sv import nit as svnit
from stdnum.th import tin as thtin
from stdnum.tn import mf as tnmf
from stdnum.tr import tckimlik as trtckimlik
from stdnum.tr import vkn as trvkn
from stdnum.tw import ubn as twubn
from stdnum.uy import rut as uyrut
from stdnum.ve import rif as verif
from stdnum.vn import mst as vnmst


class AdNrt:
    def is_valid(self, number):
        return adnrt.is_valid(number)

    def compact(self, number):
        return adnrt.compact(number)

    def format(self, number):
        return adnrt.format(number)


class AlNipt:
    def is_valid(self, number):
        return alnipt.is_valid(number)

    def compact(self, number):
        return alnipt.compact(number)


class ArCuit:
    def is_valid(self, number):
        return arcuit.is_valid(number)

    def compact(self, number):
        return arcuit.compact(number)

    def format(self, number):
        return arcuit.format(number)


class AtUid:
    def is_valid(self, number):
        return atuid.is_valid(number)

    def compact(self, number):
        return atuid.compact(number)


class AuAbn:
    def is_valid(self, number):
        return auabn.is_valid(number)

    def compact(self, number):
        return auabn.compact(number)

    def format(self, number):
        return auabn.format(number)


class BeVat:
    def is_valid(self, number):
        return bevat.is_valid(number)

    def compact(self, number):
        return bevat.compact(number)


class BgVat:
    def is_valid(self, number):
        return bgvat.is_valid(number)

    def compact(self, number):
        return bgvat.compact(number)


class BrCnpj:
    def is_valid(self, number):
        return brcnpj.is_valid(number)

    def compact(self, number):
        return brcnpj.compact(number)

    def format(self, number):
        return brcnpj.format(number)


class BrCpf:
    def is_valid(self, number):
        return brcpf.is_valid(number)

    def compact(self, number):
        return brcpf.compact(number)

    def format(self, number):
        return brcpf.format(number)


class ByUnp:
    def is_valid(self, number):
        return byunp.is_valid(number)

    def compact(self, number):
        return byunp.compact(number)


class CaBn:
    def is_valid(self, number):
        return cabn.is_valid(number)

    def compact(self, number):
        return cabn.compact(number)


class ChVat:
    def is_valid(self, number):
        return chvat.is_valid(number)

    def compact(self, number):
        return chvat.compact(number)

    def format(self, number):
        return chvat.format(number)


class ClRut:
    def is_valid(self, number):
        return clrut.is_valid(number)

    def compact(self, number):
        return clrut.compact(number)

    def format(self, number):
        return clrut.format(number)


class CnUscc:
    def is_valid(self, number):
        return cnuscc.is_valid(number)

    def compact(self, number):
        return cnuscc.compact(number)

    def format(self, number):
        return cnuscc.format(number)


class CoNit:
    def is_valid(self, number):
        return conit.is_valid(number)

    def compact(self, number):
        return conit.compact(number)

    def format(self, number):
        return conit.format(number)


class CrCpj:
    def is_valid(self, number):
        return crcpj.is_valid(number)

    def compact(self, number):
        return crcpj.compact(number)

    def format(self, number):
        return crcpj.format(number)


class CyVat:
    def is_valid(self, number):
        return cyvat.is_valid(number)

    def compact(self, number):
        return cyvat.compact(number)


class CzDic:
    def is_valid(self, number):
        return czdic.is_valid(number)

    def compact(self, number):
        return czdic.compact(number)


class DeStnr:
    def is_valid(self, number):
        return destnr.is_valid(number)

    def compact(self, number):
        return destnr.compact(number)

    def format(self, number):
        return destnr.format(number)


class DeVat:
    def is_valid(self, number):
        return devat.is_valid(number)

    def compact(self, number):
        return devat.compact(number)


class DkCvr:
    def is_valid(self, number):
        return dkcvr.is_valid(number)

    def compact(self, number):
        return dkcvr.compact(number)


class DoCedula:
    def is_valid(self, number):
        return docedula.is_valid(number)

    def compact(self, number):
        return docedula.compact(number)

    def format(self, number):
        return docedula.format(number)


class DoRnc:
    def is_valid(self, number):
        return dornc.is_valid(number)

    def compact(self, number):
        return dornc.compact(number)

    def format(self, number):
        return dornc.format(number)


class DzNif:
    def is_valid(self, number):
        return dznif.is_valid(number)

    def compact(self, number):
        return dznif.compact(number)

    def format(self, number):
        return dznif.format(number)


class EcRuc:
    def is_valid(self, number):
        return ecruc.is_valid(number)

    def compact(self, number):
        return ecruc.compact(number)


class EeKmkr:
    def is_valid(self, number):
        return eekmkr.is_valid(number)

    def compact(self, number):
        return eekmkr.compact(number)


class EgTn:
    def is_valid(self, number):
        return egtn.is_valid(number)

    def compact(self, number):
        return egtn.compact(number)

    def format(self, number):
        return egtn.format(number)


class EsNif:
    def is_valid(self, number):
        return esnif.is_valid(number)

    def compact(self, number):
        return esnif.compact(number)


class FiAlv:
    def is_valid(self, number):
        return fialv.is_valid(number)

    def compact(self, number):
        return fialv.compact(number)


class FoVn:
    def is_valid(self, number):
        return fovn.is_valid(number)

    def compact(self, number):
        return fovn.compact(number)

    def format(self, number):
        return fovn.format(number)


class FrTva:
    def is_valid(self, number):
        return frtva.is_valid(number)

    def compact(self, number):
        return frtva.compact(number)


class GbVat:
    def is_valid(self, number):
        return gbvat.is_valid(number)

    def compact(self, number):
        return gbvat.compact(number)

    def format(self, number):
        return gbvat.format(number)


class GhTin:
    def is_valid(self, number):
        return ghtin.is_valid(number)

    def compact(self, number):
        return ghtin.compact(number)


class GnNifp:
    def is_valid(self, number):
        return gnnifp.is_valid(number)

    def compact(self, number):
        return gnnifp.compact(number)

    def format(self, number):
        return gnnifp.format(number)


class GrVat:
    def is_valid(self, number):
        return grvat.is_valid(number)

    def compact(self, number):
        return grvat.compact(number)


class GtNit:
    def is_valid(self, number):
        return gtnit.is_valid(number)

    def compact(self, number):
        return gtnit.compact(number)

    def format(self, number):
        return gtnit.format(number)


class HrOib:
    def is_valid(self, number):
        return hroib.is_valid(number)

    def compact(self, number):
        return hroib.compact(number)


class HuAnum:
    def is_valid(self, number):
        return huanum.is_valid(number)

    def compact(self, number):
        return huanum.compact(number)


class IdNpwp:
    def is_valid(self, number):
        return idnpwp.is_valid(number)

    def compact(self, number):
        return idnpwp.compact(number)

    def format(self, number):
        return idnpwp.format(number)


class IeVat:
    def is_valid(self, number):
        return ievat.is_valid(number)

    def compact(self, number):
        return ievat.compact(number)


class IlHp:
    def is_valid(self, number):
        return ilhp.is_valid(number)

    def compact(self, number):
        return ilhp.compact(number)

    def format(self, number):
        return ilhp.format(number)


class IlIdnr:
    def is_valid(self, number):
        return ilidnr.is_valid(number)

    def compact(self, number):
        return ilidnr.compact(number)

    def format(self, number):
        return ilidnr.format(number)


class InGstin:
    def is_valid(self, number):
        return ingstin.is_valid(number)

    def compact(self, number):
        return ingstin.compact(number)


class IsVsk:
    def is_valid(self, number):
        return isvsk.is_valid(number)

    def compact(self, number):
        return isvsk.compact(number)


class ItIva:
    def is_valid(self, number):
        return itiva.is_valid(number)

    def compact(self, number):
        return itiva.compact(number)


class JpCn:
    def is_valid(self, number):
        return jpcn.is_valid(number)

    def compact(self, number):
        return jpcn.compact(number)

    def format(self, number):
        return jpcn.format(number)


class KePin:
    def is_valid(self, number):
        return kepin.is_valid(number)

    def compact(self, number):
        return kepin.compact(number)

    def format(self, number):
        return kepin.format(number)


class KrBrn:
    def is_valid(self, number):
        return krbrn.is_valid(number)

    def compact(self, number):
        return krbrn.compact(number)

    def format(self, number):
        return krbrn.format(number)


class LtPvm:
    def is_valid(self, number):
        return ltpvm.is_valid(number)

    def compact(self, number):
        return ltpvm.compact(number)


class LuTva:
    def is_valid(self, number):
        return lutva.is_valid(number)

    def compact(self, number):
        return lutva.compact(number)


class LvPvn:
    def is_valid(self, number):
        return lvpvn.is_valid(number)

    def compact(self, number):
        return lvpvn.compact(number)


class MaIce:
    def is_valid(self, number):
        return maice.is_valid(number)

    def compact(self, number):
        return maice.compact(number)

    def format(self, number):
        return maice.format(number)


class McTva:
    def is_valid(self, number):
        return mctva.is_valid(number)

    def compact(self, number):
        return mctva.compact(number)


class MePib:
    def is_valid(self, number):
        return mepib.is_valid(number)

    def compact(self, number):
        return mepib.compact(number)

    def format(self, number):
        return mepib.format(number)


class MkEdb:
    def is_valid(self, number):
        return mkedb.is_valid(number)

    def compact(self, number):
        return mkedb.compact(number)

    def format(self, number):
        return mkedb.format(number)


class MtVat:
    def is_valid(self, number):
        return mtvat.is_valid(number)

    def compact(self, number):
        return mtvat.compact(number)


class MxRfc:
    def is_valid(self, number):
        return mxrfc.is_valid(number)

    def compact(self, number):
        return mxrfc.compact(number)

    def format(self, number):
        return mxrfc.format(number)


class NlBtw:
    def is_valid(self, number):
        return nlbtw.is_valid(number)

    def compact(self, number):
        return nlbtw.compact(number)


class NoMva:
    def is_valid(self, number):
        return nomva.is_valid(number)

    def compact(self, number):
        return nomva.compact(number)

    def format(self, number):
        return nomva.format(number)


class NzIrd:
    def is_valid(self, number):
        return nzird.is_valid(number)

    def compact(self, number):
        return nzird.compact(number)

    def format(self, number):
        return nzird.format(number)


class PeRuc:
    def is_valid(self, number):
        return peruc.is_valid(number)

    def compact(self, number):
        return peruc.compact(number)


class PlNip:
    def is_valid(self, number):
        return plnip.is_valid(number)

    def compact(self, number):
        return plnip.compact(number)

    def format(self, number):
        return plnip.format(number)


class PtNif:
    def is_valid(self, number):
        return ptnif.is_valid(number)

    def compact(self, number):
        return ptnif.compact(number)


class PyRuc:
    def is_valid(self, number):
        return pyruc.is_valid(number)

    def compact(self, number):
        return pyruc.compact(number)

    def format(self, number):
        return pyruc.format(number)


class RoCf:
    def is_valid(self, number):
        return rocf.is_valid(number)

    def compact(self, number):
        return rocf.compact(number)


class RsPib:
    def is_valid(self, number):
        return rspib.is_valid(number)

    def compact(self, number):
        return rspib.compact(number)


class RuInn:
    def is_valid(self, number):
        return ruinn.is_valid(number)

    def compact(self, number):
        return ruinn.compact(number)


class SeVat:
    def is_valid(self, number):
        return sevat.is_valid(number)

    def compact(self, number):
        return sevat.compact(number)


class SgUen:
    def is_valid(self, number):
        return sguen.is_valid(number)

    def compact(self, number):
        return sguen.compact(number)

    def format(self, number):
        return sguen.format(number)


class SiDdv:
    def is_valid(self, number):
        return siddv.is_valid(number)

    def compact(self, number):
        return siddv.compact(number)


class SkDph:
    def is_valid(self, number):
        return skdph.is_valid(number)

    def compact(self, number):
        return skdph.compact(number)


class SmCoe:
    def is_valid(self, number):
        return smcoe.is_valid(number)

    def compact(self, number):
        return smcoe.compact(number)


class SvNit:
    def is_valid(self, number):
        return svnit.is_valid(number)

    def compact(self, number):
        return svnit.compact(number)

    def format(self, number):
        return svnit.format(number)


class ThTin:
    def is_valid(self, number):
        return thtin.is_valid(number)

    def compact(self, number):
        return thtin.compact(number)

    def format(self, number):
        return thtin.format(number)


class TnMf:
    def is_valid(self, number):
        return tnmf.is_valid(number)

    def compact(self, number):
        return tnmf.compact(number)

    def format(self, number):
        return tnmf.format(number)


class TrTckimlik:
    def is_valid(self, number):
        return trtckimlik.is_valid(number)

    def compact(self, number):
        return trtckimlik.compact(number)


class TrVkn:
    def is_valid(self, number):
        return trvkn.is_valid(number)

    def compact(self, number):
        return trvkn.compact(number)


class TwUbn:
    def is_valid(self, number):
        return twubn.is_valid(number)

    def compact(self, number):
        return twubn.compact(number)

    def format(self, number):
        return twubn.format(number)


class UyRut:
    def is_valid(self, number):
        return uyrut.is_valid(number)

    def compact(self, number):
        return uyrut.compact(number)

    def format(self, number):
        return uyrut.format(number)


class VeRif:
    def is_valid(self, number):
        return verif.is_valid(number)

    def compact(self, number):
        return verif.compact(number)


class VnMst:
    def is_valid(self, number):
        return vnmst.is_valid(number)

    def compact(self, number):
        return vnmst.compact(number)

    def format(self, number):
        return vnmst.format(number)


_modules = {
    'ad/vat': AdNrt(),
    'al/nipt': AlNipt(),
    'al/vat': AlNipt(),
    'ar/vat': ArCuit(),
    'at/vat': AtUid(),
    'au/vat': AuAbn(),
    'be/vat': BeVat(),
    'bg/vat': BgVat(),
    'br/cpf': BrCpf(),
    'br/vat': BrCnpj(),
    'by/vat': ByUnp(),
    'ca/vat': CaBn(),
    'ch/vat': ChVat(),
    'cl/vat': ClRut(),
    'cn/vat': CnUscc(),
    'co/vat': CoNit(),
    'cr/vat': CrCpj(),
    'cy/vat': CyVat(),
    'cz/vat': CzDic(),
    'de/stnr': DeStnr(),
    'de/vat': DeVat(),
    'dk/vat': DkCvr(),
    'do/cedula': DoCedula(),
    'do/vat': DoRnc(),
    'dz/vat': DzNif(),
    'ec/vat': EcRuc(),
    'ee/vat': EeKmkr(),
    'eg/vat': EgTn(),
    'es/vat': EsNif(),
    'fi/vat': FiAlv(),
    'fo/vat': FoVn(),
    'fr/vat': FrTva(),
    'gb/vat': GbVat(),
    'gh/vat': GhTin(),
    'gn/vat': GnNifp(),
    'gr/vat': GrVat(),
    'gt/vat': GtNit(),
    'hr/vat': HrOib(),
    'hu/vat': HuAnum(),
    'id/vat': IdNpwp(),
    'ie/vat': IeVat(),
    'il/idnr': IlIdnr(),
    'il/vat': IlHp(),
    'in/vat': InGstin(),
    'is/vat': IsVsk(),
    'is_/vsk': IsVsk(),
    'it/vat': ItIva(),
    'jp/vat': JpCn(),
    'ke/vat': KePin(),
    'kr/vat': KrBrn(),
    'lt/vat': LtPvm(),
    'lu/vat': LuTva(),
    'lv/vat': LvPvn(),
    'ma/vat': MaIce(),
    'mc/vat': McTva(),
    'me/vat': MePib(),
    'mk/vat': MkEdb(),
    'mt/vat': MtVat(),
    'mx/vat': MxRfc(),
    'nl/vat': NlBtw(),
    'no/vat': NoMva(),
    'nz/vat': NzIrd(),
    'pe/vat': PeRuc(),
    'pl/vat': PlNip(),
    'pt/vat': PtNif(),
    'py/vat': PyRuc(),
    'ro/vat': RoCf(),
    'rs/vat': RsPib(),
    'ru/vat': RuInn(),
    'se/vat': SeVat(),
    'sg/vat': SgUen(),
    'si/vat': SiDdv(),
    'sk/vat': SkDph(),
    'sm/vat': SmCoe(),
    'sv/vat': SvNit(),
    'th/tin': ThTin(),
    'tn/vat': TnMf(),
    'tr/tckimlik': TrTckimlik(),
    'tr/vat': TrVkn(),
    'tr/vkn': TrVkn(),
    'tw/vat': TwUbn(),
    'uy/vat': UyRut(),
    've/vat': VeRif(),
    'vn/vat': VnMst(),
}


def get_cc_module(cc, name):
    """Find the country-specific named module."""
    return _modules.get(cc.lower() + '/' + name)
