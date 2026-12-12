import {linearQueryGuides,linearQueryFacts} from './linear_query_guide.mjs';
import {selfQueryGuides,selfQueryFacts} from './self_query_guide.mjs';
import {planarQueryGuides,planarQueryFacts} from './planar_query_guide.mjs';
import {nativeDomainGuides,nativeDomainFacts} from './native_domain_guide.mjs';
import {planeGuides,planeFacts} from './curve_plane_guide.mjs';
import {curveCertificateGuides,curveCertificateFacts} from './curve_certificate_guides.mjs';
import {angleADGuides,angleADFacts} from './angle_ad_guides.mjs';
import {curveEditGuides,curveEditFacts} from './curve_edit_guides.mjs';
import {analyticOffsetGuides,analyticOffsetFacts} from './analytic_offset_guide.mjs';
// 同属Curve的展示指南统一轻量装配，不在总目录重复各叶的分派。
export const curveGuides={...curveEditGuides,...angleADGuides,...curveCertificateGuides,...planeGuides,...nativeDomainGuides,...analyticOffsetGuides,...planarQueryGuides,...selfQueryGuides,...linearQueryGuides};
export const curveFacts=s=>curveEditFacts(s)||angleADFacts(s)||curveCertificateFacts(s)||planeFacts(s)||nativeDomainFacts(s)||analyticOffsetFacts(s)||planarQueryFacts(s)||selfQueryFacts(s)||linearQueryFacts(s);
