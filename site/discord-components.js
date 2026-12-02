/*! Bundle of @skyra/discord-components-core 4.0.2 with lit 3.3.3, lit-html, lit-element,
 * @lit/reactive-element and @lit/context, for the demo on the lbbot site.
 * Rebuild: in an empty folder, npm i @skyra/discord-components-core@4.0.2, write entry.js containing
 * import "@skyra/discord-components-core";  then  bun build entry.js --minify --outfile site/discord-components.js
 * and put this comment back on top.
 *
 * @skyra/discord-components-core:
 * # The MIT License (MIT)
 *
 * Copyright © `2020` `Aura Román, Jeroen Claassens`
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy of
 * this software and associated documentation files (the “Software”), to deal in
 * the Software without restriction, including without limitation the rights to
 * use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
 * the Software, and to permit persons to whom the Software is furnished to do so,
 * subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED “AS IS”, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
 * FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
 * COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER
 * IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
 * CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
 *
 * lit, lit-html, lit-element, @lit/reactive-element, @lit/context:
 * BSD 3-Clause License
 *
 * Copyright (c) 2017 Google LLC. All rights reserved.
 *
 * Redistribution and use in source and binary forms, with or without
 * modification, are permitted provided that the following conditions are met:
 *
 * 1. Redistributions of source code must retain the above copyright notice, this
 *    list of conditions and the following disclaimer.
 *
 * 2. Redistributions in binary form must reproduce the above copyright notice,
 *    this list of conditions and the following disclaimer in the documentation
 *    and/or other materials provided with the distribution.
 *
 * 3. Neither the name of the copyright holder nor the names of its
 *    contributors may be used to endorse or promote products derived from
 *    this software without specific prior written permission.
 *
 * THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
 * AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
 * IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
 * DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE
 * FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
 * DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
 * SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
 * CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
 * OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
 * OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
 */
var Xi=globalThis,Rs=Xi.ShadowRoot&&(Xi.ShadyCSS===void 0||Xi.ShadyCSS.nativeShadow)&&"adoptedStyleSheets"in Document.prototype&&"replace"in CSSStyleSheet.prototype,Bs=Symbol(),ar=new WeakMap;class Us{constructor(t,i,s){if(this._$cssResult$=!0,s!==Bs)throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");this.cssText=t,this._strings=i}get styleSheet(){let t=this._styleSheet,i=this._strings;if(Rs&&t===void 0){let s=i!==void 0&&i.length===1;if(s)t=ar.get(i);if(t===void 0){if((this._styleSheet=t=new CSSStyleSheet).replaceSync(this.cssText),s)ar.set(i,t)}}return t}toString(){return this.cssText}}var Yr=(t)=>{if(t._$cssResult$===!0)return t.cssText;else if(typeof t==="number")return t;else throw Error(`Value passed to 'css' function must be a 'css' function result: ${t}. Use 'unsafeCSS' to pass non-literal values, but take care to ensure page security.`)},Qr=(t)=>new Us(typeof t==="string"?t:String(t),void 0,Bs),F=(t,...i)=>{let s=t.length===1?t[0]:i.reduce((e,a,u)=>e+Yr(a)+t[u+1],t[0]);return new Us(s,t,Bs)},rr=(t,i)=>{if(Rs)t.adoptedStyleSheets=i.map((s)=>s instanceof CSSStyleSheet?s:s.styleSheet);else for(let s of i){let e=document.createElement("style"),a=Xi.litNonce;if(a!==void 0)e.setAttribute("nonce",a);e.textContent=s.cssText,t.appendChild(e)}},Gr=(t)=>{let i="";for(let s of t.cssRules)i+=s.cssText;return Qr(i)},Fs=Rs?(t)=>t:(t)=>t instanceof CSSStyleSheet?Gr(t):t;var{is:Jr,defineProperty:Xr,getOwnPropertyDescriptor:or,getOwnPropertyNames:Kr,getOwnPropertySymbols:eo,getPrototypeOf:lr}=Object,to=!1,Ae=globalThis;if(to)Ae.customElements??=customElements;var Ue=!0,Ke,nr=Ae.trustedTypes,io=nr?nr.emptyScript:"",hr=Ue?Ae.reactiveElementPolyfillSupportDevMode:Ae.reactiveElementPolyfillSupport;if(Ue)Ae.litIssuedWarnings??=new Set,Ke=(t,i)=>{if(i+=` See https://lit.dev/msg/${t} for more information.`,!Ae.litIssuedWarnings.has(i)&&!Ae.litIssuedWarnings.has(t))console.warn(i),Ae.litIssuedWarnings.add(i)},queueMicrotask(()=>{if(Ke("dev-mode","Lit is in dev mode. Not recommended for production!"),Ae.ShadyDOM?.inUse&&hr===void 0)Ke("polyfill-support-missing","Shadow DOM is being polyfilled via `ShadyDOM` but the `polyfill-support` module has not been loaded.")});var so=Ue?(t)=>{if(!Ae.emitLitDebugLogEvents)return;Ae.dispatchEvent(new CustomEvent("lit-debug",{detail:t}))}:void 0,si=(t,i)=>t,bi={toAttribute(t,i){switch(i){case Boolean:t=t?io:null;break;case Object:case Array:t=t==null?t:JSON.stringify(t);break}return t},fromAttribute(t,i){let s=t;switch(i){case Boolean:s=t!==null;break;case Number:s=t===null?null:Number(t);break;case Object:case Array:try{s=JSON.parse(t)}catch(e){s=null}break}return s}},Ki=(t,i)=>!Jr(t,i),cr={attribute:!0,type:String,converter:bi,reflect:!1,useDefault:!1,hasChanged:Ki};Symbol.metadata??=Symbol("metadata");Ae.litPropertyMetadata??=new WeakMap;class Fe extends HTMLElement{static addInitializer(t){this.__prepare(),(this._initializers??=[]).push(t)}static get observedAttributes(){return this.finalize(),this.__attributeToPropertyMap&&[...this.__attributeToPropertyMap.keys()]}static createProperty(t,i=cr){if(i.state)i.attribute=!1;if(this.__prepare(),this.prototype.hasOwnProperty(t))i=Object.create(i),i.wrapped=!0;if(this.elementProperties.set(t,i),!i.noAccessor){let s=Ue?Symbol.for(`${String(t)} (@property() cache)`):Symbol(),e=this.getPropertyDescriptor(t,s,i);if(e!==void 0)Xr(this.prototype,t,e)}}static getPropertyDescriptor(t,i,s){let{get:e,set:a}=or(this.prototype,t)??{get(){return this[i]},set(u){this[i]=u}};if(Ue&&e==null){if("value"in(or(this.prototype,t)??{}))throw Error(`Field ${JSON.stringify(String(t))} on ${this.name} was declared as a reactive property but it's actually declared as a value on the prototype. Usually this is due to using @property or @state on a method.`);Ke("reactive-property-without-getter",`Field ${JSON.stringify(String(t))} on ${this.name} was declared as a reactive property but it does not have a getter. This will be an error in a future version of Lit.`)}return{get:e,set(u){let n=e?.call(this);a?.call(this,u),this.requestUpdate(t,n,s)},configurable:!0,enumerable:!0}}static getPropertyOptions(t){return this.elementProperties.get(t)??cr}static __prepare(){if(this.hasOwnProperty(si("elementProperties",this)))return;let t=lr(this);if(t.finalize(),t._initializers!==void 0)this._initializers=[...t._initializers];this.elementProperties=new Map(t.elementProperties)}static finalize(){if(this.hasOwnProperty(si("finalized",this)))return;if(this.finalized=!0,this.__prepare(),this.hasOwnProperty(si("properties",this))){let i=this.properties,s=[...Kr(i),...eo(i)];for(let e of s)this.createProperty(e,i[e])}let t=this[Symbol.metadata];if(t!==null){let i=litPropertyMetadata.get(t);if(i!==void 0)for(let[s,e]of i)this.elementProperties.set(s,e)}this.__attributeToPropertyMap=new Map;for(let[i,s]of this.elementProperties){let e=this.__attributeNameForProperty(i,s);if(e!==void 0)this.__attributeToPropertyMap.set(e,i)}if(this.elementStyles=this.finalizeStyles(this.styles),Ue){if(this.hasOwnProperty("createProperty"))Ke("no-override-create-property","Overriding ReactiveElement.createProperty() is deprecated. The override will not be called with standard decorators");if(this.hasOwnProperty("getPropertyDescriptor"))Ke("no-override-get-property-descriptor","Overriding ReactiveElement.getPropertyDescriptor() is deprecated. The override will not be called with standard decorators")}}static finalizeStyles(t){let i=[];if(Array.isArray(t)){let s=new Set(t.flat(1/0).reverse());for(let e of s)i.unshift(Fs(e))}else if(t!==void 0)i.push(Fs(t));return i}static __attributeNameForProperty(t,i){let s=i.attribute;return s===!1?void 0:typeof s==="string"?s:typeof t==="string"?t.toLowerCase():void 0}constructor(){super();this.__instanceProperties=void 0,this.isUpdatePending=!1,this.hasUpdated=!1,this.__reflectingProperty=null,this.__initialize()}__initialize(){this.__updatePromise=new Promise((t)=>this.enableUpdating=t),this._$changedProperties=new Map,this.__saveInstanceProperties(),this.requestUpdate(),this.constructor._initializers?.forEach((t)=>t(this))}addController(t){if((this.__controllers??=new Set).add(t),this.renderRoot!==void 0&&this.isConnected)t.hostConnected?.()}removeController(t){this.__controllers?.delete(t)}__saveInstanceProperties(){let t=new Map,i=this.constructor.elementProperties;for(let s of i.keys())if(this.hasOwnProperty(s))t.set(s,this[s]),delete this[s];if(t.size>0)this.__instanceProperties=t}createRenderRoot(){let t=this.shadowRoot??this.attachShadow(this.constructor.shadowRootOptions);return rr(t,this.constructor.elementStyles),t}connectedCallback(){this.renderRoot??=this.createRenderRoot(),this.enableUpdating(!0),this.__controllers?.forEach((t)=>t.hostConnected?.())}enableUpdating(t){}disconnectedCallback(){this.__controllers?.forEach((t)=>t.hostDisconnected?.())}attributeChangedCallback(t,i,s){this._$attributeToProperty(t,s)}__propertyToAttribute(t,i){let e=this.constructor.elementProperties.get(t),a=this.constructor.__attributeNameForProperty(t,e);if(a!==void 0&&e.reflect===!0){let n=(e.converter?.toAttribute!==void 0?e.converter:bi).toAttribute(i,e.type);if(Ue&&this.constructor.enabledWarnings.includes("migration")&&n===void 0)Ke("undefined-attribute-value",`The attribute value for the ${t} property is undefined on element ${this.localName}. The attribute will be removed, but in the previous version of \`ReactiveElement\`, the attribute would not have changed.`);if(this.__reflectingProperty=t,n==null)this.removeAttribute(a);else this.setAttribute(a,n);this.__reflectingProperty=null}}_$attributeToProperty(t,i){let s=this.constructor,e=s.__attributeToPropertyMap.get(t);if(e!==void 0&&this.__reflectingProperty!==e){let a=s.getPropertyOptions(e),u=typeof a.converter==="function"?{fromAttribute:a.converter}:a.converter?.fromAttribute!==void 0?a.converter:bi;this.__reflectingProperty=e;let n=u.fromAttribute(i,a.type);this[e]=n??this.__defaultValues?.get(e)??n,this.__reflectingProperty=null}}requestUpdate(t,i,s,e=!1,a){if(t!==void 0){if(Ue&&t instanceof Event)Ke("","The requestUpdate() method was called with an Event as the property name. This is probably a mistake caused by binding this.requestUpdate as an event listener. Instead bind a function that will call it with no arguments: () => this.requestUpdate()");let u=this.constructor;if(e===!1)a=this[t];if(s??=u.getPropertyOptions(t),(s.hasChanged??Ki)(a,i)||s.useDefault&&s.reflect&&a===this.__defaultValues?.get(t)&&!this.hasAttribute(u.__attributeNameForProperty(t,s)))this._$changeProperty(t,i,s);else return}if(this.isUpdatePending===!1)this.__updatePromise=this.__enqueueUpdate()}_$changeProperty(t,i,{useDefault:s,reflect:e,wrapped:a},u){if(s&&!(this.__defaultValues??=new Map).has(t)){if(this.__defaultValues.set(t,u??i??this[t]),a!==!0||u!==void 0)return}if(!this._$changedProperties.has(t)){if(!this.hasUpdated&&!s)i=void 0;this._$changedProperties.set(t,i)}if(e===!0&&this.__reflectingProperty!==t)(this.__reflectingProperties??=new Set).add(t)}async __enqueueUpdate(){this.isUpdatePending=!0;try{await this.__updatePromise}catch(i){Promise.reject(i)}let t=this.scheduleUpdate();if(t!=null)await t;return!this.isUpdatePending}scheduleUpdate(){let t=this.performUpdate();if(Ue&&this.constructor.enabledWarnings.includes("async-perform-update")&&typeof t?.then==="function")Ke("async-perform-update",`Element ${this.localName} returned a Promise from performUpdate(). This behavior is deprecated and will be removed in a future version of ReactiveElement.`);return t}performUpdate(){if(!this.isUpdatePending)return;if(so?.({kind:"update"}),!this.hasUpdated){if(this.renderRoot??=this.createRenderRoot(),Ue){let a=[...this.constructor.elementProperties.keys()].filter((u)=>this.hasOwnProperty(u)&&(u in lr(this)));if(a.length)throw Error(`The following properties on element ${this.localName} will not trigger updates as expected because they are set using class fields: ${a.join(", ")}. Native class fields and some compiled output will overwrite accessors used for detecting changes. See https://lit.dev/msg/class-field-shadowing for more information.`)}if(this.__instanceProperties){for(let[e,a]of this.__instanceProperties)this[e]=a;this.__instanceProperties=void 0}let s=this.constructor.elementProperties;if(s.size>0)for(let[e,a]of s){let{wrapped:u}=a,n=this[e];if(u===!0&&!this._$changedProperties.has(e)&&n!==void 0)this._$changeProperty(e,void 0,a,n)}}let t=!1,i=this._$changedProperties;try{if(t=this.shouldUpdate(i),t)this.willUpdate(i),this.__controllers?.forEach((s)=>s.hostUpdate?.()),this.update(i);else this.__markUpdated()}catch(s){throw t=!1,this.__markUpdated(),s}if(t)this._$didUpdate(i)}willUpdate(t){}_$didUpdate(t){if(this.__controllers?.forEach((i)=>i.hostUpdated?.()),!this.hasUpdated)this.hasUpdated=!0,this.firstUpdated(t);if(this.updated(t),Ue&&this.isUpdatePending&&this.constructor.enabledWarnings.includes("change-in-update"))Ke("change-in-update",`Element ${this.localName} scheduled an update (generally because a property was set) after an update completed, causing a new update to be scheduled. This is inefficient and should be avoided unless the next update can only be scheduled as a side effect of the previous update.`)}__markUpdated(){this._$changedProperties=new Map,this.isUpdatePending=!1}get updateComplete(){return this.getUpdateComplete()}getUpdateComplete(){return this.__updatePromise}shouldUpdate(t){return!0}update(t){this.__reflectingProperties&&=this.__reflectingProperties.forEach((i)=>this.__propertyToAttribute(i,this[i])),this.__markUpdated()}updated(t){}firstUpdated(t){}}Fe.elementStyles=[];Fe.shadowRootOptions={mode:"open"};Fe[si("elementProperties",Fe)]=new Map;Fe[si("finalized",Fe)]=new Map;hr?.({ReactiveElement:Fe});if(Ue){Fe.enabledWarnings=["change-in-update","async-perform-update"];let t=function(i){if(!i.hasOwnProperty(si("enabledWarnings",i)))i.enabledWarnings=i.enabledWarnings.slice()};Fe.enableWarning=function(i){if(t(this),!this.enabledWarnings.includes(i))this.enabledWarnings.push(i)},Fe.disableWarning=function(i){t(this);let s=this.enabledWarnings.indexOf(i);if(s>=0)this.enabledWarnings.splice(s,1)}}(Ae.reactiveElementVersions??=[]).push("2.1.2");if(Ue&&Ae.reactiveElementVersions.length>1)queueMicrotask(()=>{Ke("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var qe=globalThis,_e=(t)=>{if(!qe.emitLitDebugLogEvents)return;qe.dispatchEvent(new CustomEvent("lit-debug",{detail:t}))},ao=0,zi;qe.litIssuedWarnings??=new Set,zi=(t,i)=>{if(i+=t?` See https://lit.dev/msg/${t} for more information.`:"",!qe.litIssuedWarnings.has(i)&&!qe.litIssuedWarnings.has(t))console.warn(i),qe.litIssuedWarnings.add(i)},queueMicrotask(()=>{zi("dev-mode","Lit is in dev mode. Not recommended for production!")});var et=qe.ShadyDOM?.inUse&&qe.ShadyDOM?.noPatch===!0?qe.ShadyDOM.wrap:(t)=>t,es=qe.trustedTypes,dr=es?es.createPolicy("lit-html",{createHTML:(t)=>t}):void 0,ro=(t)=>t,as=(t,i,s)=>ro,oo=(t)=>{if(Ft!==as)throw Error("Attempted to overwrite existing lit-html security policy. setSanitizeDOMValueFactory should be called at most once.");Ft=t},lo=()=>{Ft=as},Qs=(t,i,s)=>Ft(t,i,s),Gs="$lit$",mt=`lit$${Math.random().toFixed(9).slice(2)}$`,Js="?"+mt,no=`<${Js}>`,Ut=document,wi=()=>Ut.createComment(""),ki=(t)=>t===null||typeof t!="object"&&typeof t!="function",Xs=Array.isArray,_r=(t)=>Xs(t)||typeof t?.[Symbol.iterator]==="function",qs=`[ 	
\f\r]`,co=`[^ 	
\f\r"'\`<>=]`,ho=`[^\\s"'>=/]`,yi=/<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g,mr=1,Ws=2,mo=3,pr=/-->/g,fr=/>/g,It=new RegExp(`>|${qs}(?:(${ho}+)(${qs}*=${qs}*(?:${co}|("|')|))|$)`,"g"),po=0,ur=1,fo=2,gr=3,Zs=/'/g,Ys=/"/g,br=/^(?:script|style|textarea|title)$/i,yr=1,ts=2,is=3,Ks=1,ss=2,uo=3,go=4,vo=5,ea=6,_o=7,ta=(t)=>(i,...s)=>{if(i.some((e)=>e===void 0))console.warn(`Some template strings are undefined.
This is probably caused by illegal octal escape sequences.`);if(s.some((e)=>e?._$litStatic$))zi("",`Static values 'literal' or 'unsafeStatic' cannot be used as values to non-static templates.
Please use the static 'html' tag function. See https://lit.dev/docs/templates/expressions/#static-expressions`);return{["_$litType$"]:t,strings:i,values:s}},g=ta(yr),j=ta(ts),_c=ta(is),tt=Symbol.for("lit-noChange"),ye=Symbol.for("lit-nothing"),vr=new WeakMap,Bt=Ut.createTreeWalker(Ut,129),Ft=as;function xr(t,i){if(!Xs(t)||!t.hasOwnProperty("raw")){let s="invalid template strings array";throw s=`
          Internal Error: expected template strings to be an array
          with a 'raw' field. Faking a template strings array by
          calling html or svg like an ordinary function is effectively
          the same as calling unsafeHtml and can lead to major security
          issues, e.g. opening your code up to XSS attacks.
          If you're using the html or svg tagged template functions normally
          and still seeing this error, please file a bug at
          https://github.com/lit/lit/issues/new?template=bug_report.md
          and include information about your build tooling, if any.
        `.trim().replace(/\n */g,`
`),Error(s)}return dr!==void 0?dr.createHTML(i):i}var zr=(t,i)=>{let s=t.length-1,e=[],a=i===ts?"<svg>":i===is?"<math>":"",u,n=yi;for(let v=0;v<s;v++){let m=t[v],o=-1,r,_=0,f;while(_<m.length){if(n.lastIndex=_,f=n.exec(m),f===null)break;if(_=n.lastIndex,n===yi){if(f[mr]==="!--")n=pr;else if(f[mr]!==void 0)n=fr;else if(f[Ws]!==void 0){if(br.test(f[Ws]))u=new RegExp(`</${f[Ws]}`,"g");n=It}else if(f[mo]!==void 0)throw Error("Bindings in tag names are not supported. Please use static templates instead. See https://lit.dev/docs/templates/expressions/#static-expressions")}else if(n===It)if(f[po]===">")n=u??yi,o=-1;else if(f[ur]===void 0)o=-2;else o=n.lastIndex-f[fo].length,r=f[ur],n=f[gr]===void 0?It:f[gr]==='"'?Ys:Zs;else if(n===Ys||n===Zs)n=It;else if(n===pr||n===fr)n=yi;else n=It,u=void 0}console.assert(o===-1||n===It||n===Zs||n===Ys,"unexpected parse state B");let p=n===It&&t[v+1].startsWith("/>")?" ":"";a+=n===yi?m+no:o>=0?(e.push(r),m.slice(0,o)+Gs+m.slice(o))+mt+p:m+mt+(o===-2?v:p)}let h=a+(t[s]||"<?>")+(i===ts?"</svg>":i===is?"</math>":"");return[xr(t,h),e]};class Mi{constructor({strings:t,["_$litType$"]:i},s){this.parts=[];let e,a=0,u=0,n=t.length-1,h=this.parts,[v,m]=zr(t,i);if(this.el=Mi.createElement(v,s),Bt.currentNode=this.el.content,i===ts||i===is){let o=this.el.content.firstChild;o.replaceWith(...o.childNodes)}while((e=Bt.nextNode())!==null&&h.length<n){if(e.nodeType===1){{let o=e.localName;if(/^(?:textarea|template)$/i.test(o)&&e.innerHTML.includes(mt)){let r=`Expressions are not supported inside \`${o}\` elements. See https://lit.dev/msg/expression-in-${o} for more information.`;if(o==="template")throw Error(r);else zi("",r)}}if(e.hasAttributes()){for(let o of e.getAttributeNames())if(o.endsWith(Gs)){let r=m[u++],f=e.getAttribute(o).split(mt),p=/([.?@])?(.*)/.exec(r);h.push({type:Ks,index:a,name:p[2],strings:f,ctor:p[1]==="."?sa:p[1]==="?"?aa:p[1]==="@"?ra:ri}),e.removeAttribute(o)}else if(o.startsWith(mt))h.push({type:ea,index:a}),e.removeAttribute(o)}if(br.test(e.tagName)){let o=e.textContent.split(mt),r=o.length-1;if(r>0){e.textContent=es?es.emptyScript:"";for(let _=0;_<r;_++)e.append(o[_],wi()),Bt.nextNode(),h.push({type:ss,index:++a});e.append(o[r],wi())}}}else if(e.nodeType===8)if(e.data===Js)h.push({type:ss,index:a});else{let r=-1;while((r=e.data.indexOf(mt,r+1))!==-1)h.push({type:_o,index:a}),r+=mt.length-1}a++}if(m.length!==u)throw Error('Detected duplicate attribute bindings. This occurs if your template has duplicate attributes on an element tag. For example "<input ?disabled=${true} ?disabled=${false}>" contains a duplicate "disabled" attribute. The error was detected in the following template: \n`'+t.join("${...}")+"`");_e&&_e({kind:"template prep",template:this,clonableTemplate:this.el,parts:this.parts,strings:t})}static createElement(t,i){let s=Ut.createElement("template");return s.innerHTML=t,s}}function qt(t,i,s=t,e){if(i===tt)return i;let a=e!==void 0?s.__directives?.[e]:s.__directive,u=ki(i)?void 0:i._$litDirective$;if(a?.constructor!==u){if(a?._$notifyDirectiveConnectionChanged?.(!1),u===void 0)a=void 0;else a=new u(t),a._$initialize(t,s,e);if(e!==void 0)(s.__directives??=[])[e]=a;else s.__directive=a}if(a!==void 0)i=qt(t,a._$resolve(t,i.values),a,e);return i}class ia{constructor(t,i){this._$parts=[],this._$disconnectableChildren=void 0,this._$template=t,this._$parent=i}get parentNode(){return this._$parent.parentNode}get _$isConnected(){return this._$parent._$isConnected}_clone(t){let{el:{content:i},parts:s}=this._$template,e=(t?.creationScope??Ut).importNode(i,!0);Bt.currentNode=e;let a=Bt.nextNode(),u=0,n=0,h=s[0];while(h!==void 0){if(u===h.index){let v;if(h.type===ss)v=new ai(a,a.nextSibling,this,t);else if(h.type===Ks)v=new h.ctor(a,h.name,h.strings,this,t);else if(h.type===ea)v=new oa(a,this,t);this._$parts.push(v),h=s[++n]}if(u!==h?.index)a=Bt.nextNode(),u++}return Bt.currentNode=Ut,e}_update(t){let i=0;for(let s of this._$parts){if(s!==void 0)if(_e&&_e({kind:"set part",part:s,value:t[i],valueIndex:i,values:t,templateInstance:this}),s.strings!==void 0)s._$setValue(t,s,i),i+=s.strings.length-2;else s._$setValue(t[i]);i++}}}class ai{get _$isConnected(){return this._$parent?._$isConnected??this.__isConnected}constructor(t,i,s,e){this.type=ss,this._$committedValue=ye,this._$disconnectableChildren=void 0,this._$startNode=t,this._$endNode=i,this._$parent=s,this.options=e,this.__isConnected=e?.isConnected??!0,this._textSanitizer=void 0}get parentNode(){let t=et(this._$startNode).parentNode,i=this._$parent;if(i!==void 0&&t?.nodeType===11)t=i.parentNode;return t}get startNode(){return this._$startNode}get endNode(){return this._$endNode}_$setValue(t,i=this){if(this.parentNode===null)throw Error("This `ChildPart` has no `parentNode` and therefore cannot accept a value. This likely means the element containing the part was manipulated in an unsupported way outside of Lit's control such that the part's marker nodes were ejected from DOM. For example, setting the element's `innerHTML` or `textContent` can do this.");if(t=qt(this,t,i),ki(t)){if(t===ye||t==null||t===""){if(this._$committedValue!==ye)_e&&_e({kind:"commit nothing to child",start:this._$startNode,end:this._$endNode,parent:this._$parent,options:this.options}),this._$clear();this._$committedValue=ye}else if(t!==this._$committedValue&&t!==tt)this._commitText(t)}else if(t._$litType$!==void 0)this._commitTemplateResult(t);else if(t.nodeType!==void 0){if(this.options?.host===t){this._commitText("[probable mistake: rendered a template's host in itself (commonly caused by writing ${this} in a template]"),console.warn("Attempted to render the template host",t,"inside itself. This is almost always a mistake, and in dev mode ","we render some warning text. In production however, we'll ","render it, which will usually result in an error, and sometimes ","in the element disappearing from the DOM.");return}this._commitNode(t)}else if(_r(t))this._commitIterable(t);else this._commitText(t)}_insert(t){return et(et(this._$startNode).parentNode).insertBefore(t,this._$endNode)}_commitNode(t){if(this._$committedValue!==t){if(this._$clear(),Ft!==as){let i=this._$startNode.parentNode?.nodeName;if(i==="STYLE"||i==="SCRIPT"){let s="Forbidden";if(i==="STYLE")s="Lit does not support binding inside style nodes. This is a security risk, as style injection attacks can exfiltrate data and spoof UIs. Consider instead using css`...` literals to compose styles, and do dynamic styling with css custom properties, ::parts, <slot>s, and by mutating the DOM rather than stylesheets.";else s="Lit does not support binding inside script nodes. This is a security risk, as it could allow arbitrary code execution.";throw Error(s)}}_e&&_e({kind:"commit node",start:this._$startNode,parent:this._$parent,value:t,options:this.options}),this._$committedValue=this._insert(t)}}_commitText(t){if(this._$committedValue!==ye&&ki(this._$committedValue)){let i=et(this._$startNode).nextSibling;if(this._textSanitizer===void 0)this._textSanitizer=Qs(i,"data","property");t=this._textSanitizer(t),_e&&_e({kind:"commit text",node:i,value:t,options:this.options}),i.data=t}else{let i=Ut.createTextNode("");if(this._commitNode(i),this._textSanitizer===void 0)this._textSanitizer=Qs(i,"data","property");t=this._textSanitizer(t),_e&&_e({kind:"commit text",node:i,value:t,options:this.options}),i.data=t}this._$committedValue=t}_commitTemplateResult(t){let{values:i,["_$litType$"]:s}=t,e=typeof s==="number"?this._$getTemplate(t):(s.el===void 0&&(s.el=Mi.createElement(xr(s.h,s.h[0]),this.options)),s);if(this._$committedValue?._$template===e)_e&&_e({kind:"template updating",template:e,instance:this._$committedValue,parts:this._$committedValue._$parts,options:this.options,values:i}),this._$committedValue._update(i);else{let a=new ia(e,this),u=a._clone(this.options);_e&&_e({kind:"template instantiated",template:e,instance:a,parts:a._$parts,options:this.options,fragment:u,values:i}),a._update(i),_e&&_e({kind:"template instantiated and updated",template:e,instance:a,parts:a._$parts,options:this.options,fragment:u,values:i}),this._commitNode(u),this._$committedValue=a}}_$getTemplate(t){let i=vr.get(t.strings);if(i===void 0)vr.set(t.strings,i=new Mi(t));return i}_commitIterable(t){if(!Xs(this._$committedValue))this._$committedValue=[],this._$clear();let i=this._$committedValue,s=0,e;for(let a of t){if(s===i.length)i.push(e=new ai(this._insert(wi()),this._insert(wi()),this,this.options));else e=i[s];e._$setValue(a),s++}if(s<i.length)this._$clear(e&&et(e._$endNode).nextSibling,s),i.length=s}_$clear(t=et(this._$startNode).nextSibling,i){this._$notifyConnectionChanged?.(!1,!0,i);while(t!==this._$endNode){let s=et(t).nextSibling;et(t).remove(),t=s}}setConnected(t){if(this._$parent===void 0)this.__isConnected=t,this._$notifyConnectionChanged?.(t);else throw Error("part.setConnected() may only be called on a RootPart returned from render().")}}class ri{get tagName(){return this.element.tagName}get _$isConnected(){return this._$parent._$isConnected}constructor(t,i,s,e,a){if(this.type=Ks,this._$committedValue=ye,this._$disconnectableChildren=void 0,this.element=t,this.name=i,this._$parent=e,this.options=a,s.length>2||s[0]!==""||s[1]!=="")this._$committedValue=Array(s.length-1).fill(new String),this.strings=s;else this._$committedValue=ye;this._sanitizer=void 0}_$setValue(t,i=this,s,e){let a=this.strings,u=!1;if(a===void 0){if(t=qt(this,t,i,0),u=!ki(t)||t!==this._$committedValue&&t!==tt,u)this._$committedValue=t}else{let n=t;t=a[0];let h,v;for(h=0;h<a.length-1;h++){if(v=qt(this,n[s+h],i,h),v===tt)v=this._$committedValue[h];if(u||=!ki(v)||v!==this._$committedValue[h],v===ye)t=ye;else if(t!==ye)t+=(v??"")+a[h+1];this._$committedValue[h]=v}}if(u&&!e)this._commitValue(t)}_commitValue(t){if(t===ye)et(this.element).removeAttribute(this.name);else{if(this._sanitizer===void 0)this._sanitizer=Ft(this.element,this.name,"attribute");t=this._sanitizer(t??""),_e&&_e({kind:"commit attribute",element:this.element,name:this.name,value:t,options:this.options}),et(this.element).setAttribute(this.name,t??"")}}}class sa extends ri{constructor(){super(...arguments);this.type=uo}_commitValue(t){if(this._sanitizer===void 0)this._sanitizer=Ft(this.element,this.name,"property");t=this._sanitizer(t),_e&&_e({kind:"commit property",element:this.element,name:this.name,value:t,options:this.options}),this.element[this.name]=t===ye?void 0:t}}class aa extends ri{constructor(){super(...arguments);this.type=go}_commitValue(t){_e&&_e({kind:"commit boolean attribute",element:this.element,name:this.name,value:!!(t&&t!==ye),options:this.options}),et(this.element).toggleAttribute(this.name,!!t&&t!==ye)}}class ra extends ri{constructor(t,i,s,e,a){super(t,i,s,e,a);if(this.type=vo,this.strings!==void 0)throw Error(`A \`<${t.localName}>\` has a \`@${i}=...\` listener with invalid content. Event listeners in templates must have exactly one expression and no surrounding text.`)}_$setValue(t,i=this){if(t=qt(this,t,i,0)??ye,t===tt)return;let s=this._$committedValue,e=t===ye&&s!==ye||t.capture!==s.capture||t.once!==s.once||t.passive!==s.passive,a=t!==ye&&(s===ye||e);if(_e&&_e({kind:"commit event listener",element:this.element,name:this.name,value:t,options:this.options,removeListener:e,addListener:a,oldListener:s}),e)this.element.removeEventListener(this.name,this,s);if(a)this.element.addEventListener(this.name,this,t);this._$committedValue=t}handleEvent(t){if(typeof this._$committedValue==="function")this._$committedValue.call(this.options?.host??this.element,t);else this._$committedValue.handleEvent(t)}}class oa{constructor(t,i,s){this.element=t,this.type=ea,this._$disconnectableChildren=void 0,this._$parent=i,this.options=s}get _$isConnected(){return this._$parent._$isConnected}_$setValue(t){_e&&_e({kind:"commit to element binding",element:this.element,value:t,options:this.options}),qt(this,t)}}var wr={_boundAttributeSuffix:Gs,_marker:mt,_markerMatch:Js,_HTML_RESULT:yr,_getTemplateHtml:zr,_TemplateInstance:ia,_isIterable:_r,_resolveDirective:qt,_ChildPart:ai,_AttributePart:ri,_BooleanAttributePart:aa,_EventPart:ra,_PropertyPart:sa,_ElementPart:oa},bo=qe.litHtmlPolyfillSupportDevMode;bo?.(Mi,ai);(qe.litHtmlVersions??=[]).push("3.3.3");if(qe.litHtmlVersions.length>1)queueMicrotask(()=>{zi("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var xi=(t,i,s)=>{if(i==null)throw TypeError(`The container to render into may not be ${i}`);let e=ao++,a=s?.renderBefore??i,u=a._$litPart$;if(_e&&_e({kind:"begin render",id:e,value:t,container:i,options:s,part:u}),u===void 0){let n=s?.renderBefore??null;a._$litPart$=u=new ai(i.insertBefore(wi(),n),n,void 0,s??{})}return u._$setValue(t),_e&&_e({kind:"end render",id:e,value:t,container:i,options:s,part:u}),u};xi.setSanitizer=oo,xi.createSanitizer=Qs,xi._testOnlyClearSanitizerFactoryDoNotCallOrElse=lo;var yo=(t,i)=>t,la=!0,vt=globalThis,kr;if(la)vt.litIssuedWarnings??=new Set,kr=(t,i)=>{if(i+=` See https://lit.dev/msg/${t} for more information.`,!vt.litIssuedWarnings.has(i)&&!vt.litIssuedWarnings.has(t))console.warn(i),vt.litIssuedWarnings.add(i)};class q extends Fe{constructor(){super(...arguments);this.renderOptions={host:this},this.__childPart=void 0}createRenderRoot(){let t=super.createRenderRoot();return this.renderOptions.renderBefore??=t.firstChild,t}update(t){let i=this.render();if(!this.hasUpdated)this.renderOptions.isConnected=this.isConnected;super.update(t),this.__childPart=xi(i,this.renderRoot,this.renderOptions)}connectedCallback(){super.connectedCallback(),this.__childPart?.setConnected(!0)}disconnectedCallback(){super.disconnectedCallback(),this.__childPart?.setConnected(!1)}render(){return tt}}q._$litElement$=!0;q[yo("finalized",q)]=!0;vt.litElementHydrateSupport?.({LitElement:q});var xo=la?vt.litElementPolyfillSupportDevMode:vt.litElementPolyfillSupport;xo?.({LitElement:q});(vt.litElementVersions??=[]).push("4.2.2");if(la&&vt.litElementVersions.length>1)queueMicrotask(()=>{kr("multiple-versions","Multiple versions of Lit loaded. Loading multiple versions is not recommended.")});var Z=(t)=>(i,s)=>{if(s!==void 0)s.addInitializer(()=>{customElements.define(t,i)});else customElements.define(t,i)};var Mr=!0,Tr;if(Mr)globalThis.litIssuedWarnings??=new Set,Tr=(t,i)=>{if(i+=` See https://lit.dev/msg/${t} for more information.`,!globalThis.litIssuedWarnings.has(i)&&!globalThis.litIssuedWarnings.has(t))console.warn(i),globalThis.litIssuedWarnings.add(i)};var zo=(t,i,s)=>{let e=i.hasOwnProperty(s);return i.constructor.createProperty(s,t),e?Object.getOwnPropertyDescriptor(i,s):void 0},wo={attribute:!0,type:String,converter:bi,reflect:!1,hasChanged:Ki},ko=(t=wo,i,s)=>{let{kind:e,metadata:a}=s;if(Mr&&a==null)Tr("missing-class-metadata",`The class ${i} is missing decorator metadata. This could mean that you're using a compiler that supports decorators but doesn't support decorator metadata, such as TypeScript 5.1. Please update your compiler.`);let u=globalThis.litPropertyMetadata.get(a);if(u===void 0)globalThis.litPropertyMetadata.set(a,u=new Map);if(e==="setter")t=Object.create(t),t.wrapped=!0;if(u.set(s.name,t),e==="accessor"){let{name:n}=s;return{set(h){let v=i.get.call(this);i.set.call(this,h),this.requestUpdate(n,v,t,!0,h)},init(h){if(h!==void 0)this._$changeProperty(n,void 0,t,h);return h}}}else if(e==="setter"){let{name:n}=s;return function(h){let v=this[n];i.call(this,h),this.requestUpdate(n,v,t,!0,h)}}throw Error(`Unsupported decorator location: ${e}`)};function b(t){return(i,s)=>typeof s==="object"?ko(t,i,s):zo(t,i,s)}function Se(t){return b({...t,state:!0,attribute:!1})}function rs(t){return(i,s)=>{let e=typeof i==="function"?i:i[s];Object.assign(e,t)}}var Mo=!0,To;if(Mo)globalThis.litIssuedWarnings??=new Set,To=(t,i)=>{if(i+=t?` See https://lit.dev/msg/${t} for more information.`:"",!globalThis.litIssuedWarnings.has(i)&&!globalThis.litIssuedWarnings.has(t))console.warn(i),globalThis.litIssuedWarnings.add(i)};var Co=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Eo=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},$o=(()=>{let t=[Z("discord-action-row")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Co(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			display: flex;
			flex-wrap: wrap;
		}
	`;render(){return g`<slot></slot>`}static{Eo(e,s)}};return u=e})();var Do=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},jo=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},So=(()=>{let t=[Z("discord-attachments")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Do(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			display: grid;
			grid-auto-flow: row;
			grid-row-gap: 0.25rem;
			text-indent: 0;
			min-height: 0;
			min-width: 0;
			padding-top: 0.125rem;
			padding-bottom: 0.125rem;
			position: relative;
		}

		:host > * {
			justify-self: start;
			-ms-flex-item-align: start;
			align-self: start;
		}
	`;render(){return g`<slot></slot>`}static{jo(e,s)}};return u=e})();class Wt extends Event{constructor(t,i,s,e){super("context-request",{bubbles:!0,composed:!0});this.context=t,this.contextTarget=i,this.callback=s,this.subscribe=e??!1}}function pt(t){return t}class Ti{constructor(t,i,s,e){if(this.subscribe=!1,this.provided=!1,this.value=void 0,this._callback=(a,u)=>{if(this.unsubscribe){if(this.unsubscribe!==u)this.provided=!1,this.unsubscribe();if(!this.subscribe)this.unsubscribe()}if(this.value=a,this.host.requestUpdate(),!this.provided||this.subscribe){if(this.provided=!0,this.callback)this.callback(a,u)}this.unsubscribe=u},this.host=t,i.context!==void 0){let a=i;this.context=a.context,this.callback=a.callback,this.subscribe=a.subscribe??!1}else this.context=i,this.callback=s,this.subscribe=e??!1;this.host.addController(this)}hostConnected(){this.dispatchRequest()}hostDisconnected(){if(this.unsubscribe)this.unsubscribe(),this.unsubscribe=void 0}dispatchRequest(){this.host.dispatchEvent(new Wt(this.context,this.host,this._callback,this.subscribe))}}class na{get value(){return this._value}set value(t){this.setValue(t)}setValue(t,i=!1){let s=i||!Object.is(t,this._value);if(this._value=t,s)this.updateObservers()}constructor(t){if(this.subscriptions=new Map,this.updateObservers=()=>{for(let[i,{disposer:s}]of this.subscriptions)i(this._value,s)},t!==void 0)this.value=t}addCallback(t,i,s){if(!s){t(this.value);return}if(!this.subscriptions.has(t))this.subscriptions.set(t,{disposer:()=>{this.subscriptions.delete(t)},consumerHost:i});let{disposer:e}=this.subscriptions.get(t);t(this.value,e)}clearCallbacks(){this.subscriptions.clear()}}class Cr extends Event{constructor(t,i){super("context-provider",{bubbles:!0,composed:!0});this.context=t,this.contextTarget=i}}class Ci extends na{constructor(t,i,s){super(i.context!==void 0?i.initialValue:s);if(this.onContextRequest=(e)=>{if(e.context!==this.context)return;let a=e.contextTarget??e.composedPath()[0];if(a===this.host)return;e.stopPropagation(),this.addCallback(e.callback,a,e.subscribe)},this.onProviderRequest=(e)=>{if(e.context!==this.context)return;if((e.contextTarget??e.composedPath()[0])===this.host)return;let u=new Set;for(let[n,{consumerHost:h}]of this.subscriptions){if(u.has(n))continue;u.add(n),h.dispatchEvent(new Wt(this.context,h,n,!0))}e.stopPropagation()},this.host=t,i.context!==void 0)this.context=i.context;else this.context=i;this.attachListeners(),this.host.addController?.(this)}attachListeners(){this.host.addEventListener("context-request",this.onContextRequest),this.host.addEventListener("context-provider",this.onProviderRequest)}hostConnected(){this.host.dispatchEvent(new Cr(this.context,this.host))}}function ft({context:t}){return(i,s)=>{let e=new WeakMap;if(typeof s==="object")return{get(){return i.get.call(this)},set(a){return e.get(this).setValue(a),i.set.call(this,a)},init(a){return e.set(this,new Ci(this,{context:t,initialValue:a})),a}};else{i.constructor.addInitializer((n)=>{e.set(n,new Ci(n,{context:t}))});let a=Object.getOwnPropertyDescriptor(i,s),u;if(a===void 0){let n=new WeakMap;u={get(){return n.get(this)},set(h){e.get(this).setValue(h),n.set(this,h)},configurable:!0,enumerable:!0}}else{let n=a.set;u={...a,set(h){e.get(this).setValue(h),n?.call(this,h)}}}Object.defineProperty(i,s,u);return}}}function se({context:t,subscribe:i}){return(s,e)=>{if(typeof e==="object")e.addInitializer(function(){new Ti(this,{context:t,callback:(a)=>{s.set.call(this,a)},subscribe:i})});else s.constructor.addInitializer((a)=>{new Ti(a,{context:t,callback:(u)=>{a[e]=u},subscribe:i})})}}var oi={ATTRIBUTE:1,CHILD:2,PROPERTY:3,BOOLEAN_ATTRIBUTE:4,EVENT:5,ELEMENT:6},Ot=(t)=>(...i)=>({["_$litDirective$"]:t,values:i});class Zt{constructor(t){}get _$isConnected(){return this._$parent._$isConnected}_$initialize(t,i,s){this.__part=t,this._$parent=i,this.__attributeIndex=s}_$resolve(t,i){return this.update(t,i)}update(t,i){return this.render(...i)}}class Er extends Zt{constructor(t){super(t);if(t.type!==oi.ATTRIBUTE||t.name!=="class"||t.strings?.length>2)throw Error("`classMap()` can only be used in the `class` attribute and must be the only part in the attribute.")}render(t){return" "+Object.keys(t).filter((i)=>t[i]).join(" ")+" "}update(t,[i]){if(this._previousClasses===void 0){if(this._previousClasses=new Set,t.strings!==void 0)this._staticClasses=new Set(t.strings.join(" ").split(/\s/).filter((e)=>e!==""));for(let e in i)if(i[e]&&!this._staticClasses?.has(e))this._previousClasses.add(e);return this.render(i)}let s=t.element.classList;for(let e of this._previousClasses)if(!(e in i))s.remove(e),this._previousClasses.delete(e);for(let e in i){let a=!!i[e];if(a!==this._previousClasses.has(e)&&!this._staticClasses?.has(e))if(a)s.add(e),this._previousClasses.add(e);else s.remove(e),this._previousClasses.delete(e)}return tt}}var ue=Ot(Er);var Q=(t)=>t??ye;var{_ChildPart:Wh}=wr,Ho=!0,Zh=Ho&&window.ShadyDOM?.inUse&&window.ShadyDOM?.noPatch===!0?window.ShadyDOM.wrap:(t)=>t;var $r=(t)=>t.strings===void 0;var Vo=!0,Ei=(t,i)=>{let s=t._$disconnectableChildren;if(s===void 0)return!1;for(let e of s)e._$notifyDirectiveConnectionChanged?.(i,!1),Ei(e,i);return!0},ls=(t)=>{let i,s;do{if((i=t._$parent)===void 0)break;s=i._$disconnectableChildren,s.delete(t),t=i}while(s?.size===0)},Dr=(t)=>{for(let i;i=t._$parent;t=i){let s=i._$disconnectableChildren;if(s===void 0)i._$disconnectableChildren=s=new Set;else if(s.has(t))break;s.add(t),Oo(i)}};function Lo(t){if(this._$disconnectableChildren!==void 0)ls(this),this._$parent=t,Dr(this);else this._$parent=t}function Io(t,i=!1,s=0){let e=this._$committedValue,a=this._$disconnectableChildren;if(a===void 0||a.size===0)return;if(i){if(Array.isArray(e))for(let u=s;u<e.length;u++)Ei(e[u],!1),ls(e[u]);else if(e!=null)Ei(e,!1),ls(e)}else Ei(this,t)}var Oo=(t)=>{if(t.type==oi.CHILD)t._$notifyConnectionChanged??=Io,t._$reparentDisconnectables??=Lo};class $i extends Zt{constructor(){super(...arguments);this._$disconnectableChildren=void 0}_$initialize(t,i,s){super._$initialize(t,i,s),Dr(this),this.isConnected=t._$isConnected}["_$notifyDirectiveConnectionChanged"](t,i=!0){if(t!==this.isConnected)if(this.isConnected=t,t)this.reconnected?.();else this.disconnected?.();if(i)Ei(this,t),ls(this)}setValue(t){if($r(this.__part))this.__part._$setValue(t,this);else{if(Vo&&this.__attributeIndex===void 0)throw Error("Expected this.__attributeIndex to be a number");let i=[...this.__part._$committedValue];i[this.__attributeIndex]=t,this.__part._$setValue(i,this,0)}}disconnected(){}reconnected(){}}var _t=()=>new jr;class jr{}var ca=new WeakMap;class Sr extends $i{render(t){return ye}update(t,[i]){let s=i!==this._ref;if(s)this._updateRefValue(void 0);if(s||this._lastElementForRef!==this._element)this._ref=i,this._context=t.options?.host,this._updateRefValue(this._element=t.element);return ye}_updateRefValue(t){if(this._ref===void 0)return;if(!this.isConnected)t=void 0;if(typeof this._ref==="function"){let i=this._context??globalThis,s=ca.get(i);if(s===void 0)s=new WeakMap,ca.set(i,s);if(s.get(this._ref)!==void 0)this._ref.call(this._context,void 0);if(s.set(this._ref,t),t!==void 0)this._ref.call(this._context,t)}else this._ref.value=t}get _lastElementForRef(){return typeof this._ref==="function"?ca.get(this._context??globalThis)?.get(this._ref):this._ref?.value}disconnected(){if(this._lastElementForRef===this._element)this._updateRefValue(void 0)}reconnected(){this._updateRefValue(this._element)}}var We=Ot(Sr);function P(t,i,s){return t?i(t):s?.(t)}var ns=F`
	.discord-media-attachment-non-visual-media-item-container {
		justify-self: start;
		align-self: start;
		margin-top: 8px;
		max-width: 100%;
		display: flex;
		flex-direction: column;
		position: relative;
	}

	.discord-media-attachment-mosaic-item-media {
		border-radius: 2px;
		display: flex;
		flex-flow: row nowrap;
		height: 100%;
		max-height: inherit;
		max-width: 100%;
		position: relative;
	}

	.discord-media-attachment-controls {
		width: 100%;
		display: flex;
		align-items: center;
		margin-top: 4px;
		background-color: hsl(0 calc(1 * 0%) 0% / 0.6);
		border-radius: 3px;
	}

	.discord-media-attachment-video-button {
		margin-right: 8px;
	}

	.discord-media-attachment-control-icon {
		display: block;
		width: 24px;
		height: 24px;
		padding: 4px;
		cursor: pointer;
		flex: 0 0 auto;
		opacity: 0.6;
	}

	.discord-media-attachment-duration-time-wrapper {
		flex: 0 0 auto;
		margin: 4px;
		height: 12px;
	}

	.discord-media-attachment-duration-time-display {
		font-weight: 500;
		display: inline-block;
		font-family:
			'gg mono', 'Source Code Pro', Consolas, 'Andale Mono WT', 'Andale Mono', 'Lucida Console', 'Lucida Sans Typewriter', 'DejaVu Sans Mono',
			'Bitstream Vera Sans Mono', 'Liberation Mono', 'Nimbus Mono L', Monaco, 'Courier New', Courier, monospace;
		font-size: 12px;
		line-height: 12px;
		vertical-align: text-top;
	}

	.discord-media-attachment-duration-time-separator {
		margin: 0 2px;
	}

	.discord-media-attachment-non-visual-media-item-container:hover .discord-button-download-attachment {
		display: block !important;
	}

	.discord-button-download-attachment {
		display: none;
		position: absolute;
		top: -8px;
		right: -8px;
		border-radius: 5px;
		outline: color-mix(in oklab, hsl(220 calc(1 * 6.5%) 18% / 1) 100%, black 0%);
		background-color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
	}

	.discord-link-download-attachment {
		color: color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%);
		display: flex;
	}

	.discord-icon-download {
		padding: 6px;
	}
`;var Pt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Oe=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},cs=(()=>{let t=q,i,s=[],e=[],a,u=[],n=[],h,v=[],m=[],o,r=[],_=[],f,p=[],c=[],l,d=[],D=[],H,J=[],x=[],y,L=[],I=[];return class extends t{static{let C=typeof Symbol==="function"&&Symbol.metadata?Object.create(t[Symbol.metadata]??null):void 0;if(i=[Se()],a=[Se()],h=[Se()],o=[Se()],f=[Se()],l=[Se()],H=[Se()],y=[Se()],Pt(this,null,i,{kind:"accessor",name:"currentPlaybackPosition",static:!1,private:!1,access:{has:(R)=>("currentPlaybackPosition"in R),get:(R)=>R.currentPlaybackPosition,set:(R,ae)=>{R.currentPlaybackPosition=ae}},metadata:C},s,e),Pt(this,null,a,{kind:"accessor",name:"totalMediaDuration",static:!1,private:!1,access:{has:(R)=>("totalMediaDuration"in R),get:(R)=>R.totalMediaDuration,set:(R,ae)=>{R.totalMediaDuration=ae}},metadata:C},u,n),Pt(this,null,h,{kind:"accessor",name:"isPlaying",static:!1,private:!1,access:{has:(R)=>("isPlaying"in R),get:(R)=>R.isPlaying,set:(R,ae)=>{R.isPlaying=ae}},metadata:C},v,m),Pt(this,null,o,{kind:"accessor",name:"raf",static:!1,private:!1,access:{has:(R)=>("raf"in R),get:(R)=>R.raf,set:(R,ae)=>{R.raf=ae}},metadata:C},r,_),Pt(this,null,f,{kind:"accessor",name:"isMuted",static:!1,private:!1,access:{has:(R)=>("isMuted"in R),get:(R)=>R.isMuted,set:(R,ae)=>{R.isMuted=ae}},metadata:C},p,c),Pt(this,null,l,{kind:"accessor",name:"currentVolume",static:!1,private:!1,access:{has:(R)=>("currentVolume"in R),get:(R)=>R.currentVolume,set:(R,ae)=>{R.currentVolume=ae}},metadata:C},d,D),Pt(this,null,H,{kind:"accessor",name:"hasEnded",static:!1,private:!1,access:{has:(R)=>("hasEnded"in R),get:(R)=>R.hasEnded,set:(R,ae)=>{R.hasEnded=ae}},metadata:C},J,x),Pt(this,null,y,{kind:"accessor",name:"hasRunUpdate",static:!1,private:!1,access:{has:(R)=>("hasRunUpdate"in R),get:(R)=>R.hasRunUpdate,set:(R,ae)=>{R.hasRunUpdate=ae}},metadata:C},L,I),C)Object.defineProperty(this,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:C})}mediaComponentRef=_t();seekSliderRef=_t();volumeControlRef=_t();volumeControlInputRef=_t();#e=Oe(this,s,"0:00");get currentPlaybackPosition(){return this.#e}set currentPlaybackPosition(C){this.#e=C}#t=(Oe(this,e),Oe(this,u,""));get totalMediaDuration(){return this.#t}set totalMediaDuration(C){this.#t=C}#i=(Oe(this,n),Oe(this,v,!1));get isPlaying(){return this.#i}set isPlaying(C){this.#i=C}#s=(Oe(this,m),Oe(this,r,null));get raf(){return this.#s}set raf(C){this.#s=C}#a=(Oe(this,_),Oe(this,p,!1));get isMuted(){return this.#a}set isMuted(C){this.#a=C}#r=(Oe(this,c),Oe(this,d,1));get currentVolume(){return this.#r}set currentVolume(C){this.#r=C}#o=(Oe(this,D),Oe(this,J,!1));get hasEnded(){return this.#o}set hasEnded(C){this.#o=C}#l=(Oe(this,x),Oe(this,L,!1));get hasRunUpdate(){return this.#l}set hasRunUpdate(C){this.#l=C}calculateTime(C){let R=Math.floor(C/60),ae=Math.floor(C%60),fe=ae<10?`0${ae}`:`${ae}`;return`${R}:${fe}`}displayMediaDuration(){if(this.mediaComponentRef.value)this.totalMediaDuration=this.calculateTime(this.mediaComponentRef.value.duration)}setSliderMax(){if(this.mediaComponentRef.value&&this.seekSliderRef.value)this.seekSliderRef.value.max=Math.floor(this.mediaComponentRef.value.duration).toString()}displayBufferedAmount(){if(this.mediaComponentRef.value&&this.seekSliderRef.value){let C=this.mediaComponentRef.value.buffered.length-1;if(C>=0){let R=Math.floor(this.mediaComponentRef.value.buffered.end(C));this.style.setProperty("--buffered-width",`${R/Number(this.seekSliderRef.value.max)*100}%`)}}}whilePlaying=(Oe(this,I),()=>{if(this.mediaComponentRef.value&&this.seekSliderRef.value){this.seekSliderRef.value.value=Math.floor(this.mediaComponentRef.value.currentTime).toString();let C=Number(this.seekSliderRef.value.value);this.currentPlaybackPosition=this.calculateTime(C),this.style.setProperty("--seek-before-width",`${C/Number(this.seekSliderRef.value.max)*100}%`),this.raf=requestAnimationFrame(this.whilePlaying)}});handleEnded(){if(this.mediaComponentRef.value){if(this.mediaComponentRef.value.pause(),this.raf!==null)cancelAnimationFrame(this.raf);this.isPlaying=!1,this.hasEnded=!0}}handleClickPlayPauseIcon=()=>{if(this.mediaComponentRef.value){if(this.hasEnded)this.hasEnded=!1;if(this.isPlaying){if(this.mediaComponentRef.value.pause(),this.raf!==null)cancelAnimationFrame(this.raf);this.isPlaying=!1}else this.mediaComponentRef.value.play(),requestAnimationFrame(this.whilePlaying),this.isPlaying=!0}};handleSpaceToPlayPause=(C)=>{if(C.code==="Space")C.preventDefault(),C.stopPropagation(),this.handleClickPlayPauseIcon()};handleClickMuteIcon(){if(this.mediaComponentRef.value)if(this.isMuted)this.mediaComponentRef.value.muted=!1,this.isMuted=!1;else this.mediaComponentRef.value.muted=!0,this.isMuted=!0}handleSeekSliderInput(C){let R=C.target;if(this.style.setProperty("--seek-before-width",`${Number(R.value)/Number(R.max)*100}%`),this.seekSliderRef.value)this.currentPlaybackPosition=this.calculateTime(Number(this.seekSliderRef.value.value));if(this.mediaComponentRef.value&&!this.mediaComponentRef.value.paused&&this.raf!==null)cancelAnimationFrame(this.raf)}handleSeekSliderChange=()=>{if(this.mediaComponentRef.value&&this.seekSliderRef.value){if(this.mediaComponentRef.value.currentTime=Number(this.seekSliderRef.value.value),!this.mediaComponentRef.value.paused)requestAnimationFrame(this.whilePlaying)}};handleVolumeSliderInput(C){let R=C.target,{value:ae}=R;if(this.mediaComponentRef.value){let fe=Number(ae)/100;this.currentVolume=fe,this.mediaComponentRef.value.volume=fe}}handleVolumeVerticalEnter(){if(this.volumeControlRef.value)this.style.setProperty("--volume-slider-opacity","1")}handleVolumeVerticalLeave(){if(this.volumeControlRef.value)this.style.setProperty("--volume-slider-opacity","0")}handleVolumeVerticalFocus(){this.handleVolumeVerticalEnter(),this.addEventListener("keydown",this.handleVolumeControlKeyboard)}handleVolumeVerticalBlur(){this.handleVolumeVerticalLeave(),this.removeEventListener("keydown",this.handleVolumeControlKeyboard)}handleVolumeControlKeyboard(C){let R=0;if(C.code==="ArrowDown")R=-0.1;else if(C.code==="ArrowUp")R=0.1;if(R!==0)this.adjustVolume(R,C)}adjustVolume(C,R){R.preventDefault(),R.stopPropagation();let ae=this.currentVolume+C;if(ae<0.1)ae=0;else if(ae>1)ae=1;if(this.mediaComponentRef.value&&this.volumeControlInputRef.value)this.currentVolume=ae,this.mediaComponentRef.value.volume=ae,this.volumeControlInputRef.value.value=(ae*100).toString()}mediaMetadataLoaded=()=>{if(this.mediaComponentRef.value)this.displayMediaDuration(),this.setSliderMax(),this.displayBufferedAmount()};shouldUpdate(C){if(C.has("hasRunUpdate")&&C.size===1)return!1;return super.shouldUpdate(C)}firstUpdated(C){if(!this.hasRunUpdate){if(this.mediaComponentRef.value)if(this.mediaComponentRef.value.readyState>0)this.displayMediaDuration(),this.setSliderMax(),this.displayBufferedAmount();else this.mediaComponentRef.value.addEventListener("loadedmetadata",this.mediaMetadataLoaded);this.hasRunUpdate=!0,super.firstUpdated(C)}}disconnectedCallback(){super.disconnectedCallback(),this.mediaComponentRef.value?.removeEventListener("loadedmetadata",this.mediaMetadataLoaded)}}})();var hs=F`
	.discord-media-attachment-horizontal {
		width: 100%;
		display: flex;
		align-self: stretch;
	}

	.discord-media-attachment-media-bar-interaction {
		position: relative;
		flex: 1 1 auto;
		align-self: stretch;
		display: flex;
		align-items: center;
		cursor: pointer;
		margin: 0 7px;
	}

	.discord-media-attachment-playback-control {
		position: relative;
		flex: 1 1 auto;
		height: 6px;
		background-color: hsl(210 calc(1 * 9.3%) 78.8% / 0.3);
	}

	.discord-media-attachment-playback-control:hover {
		box-shadow: 0 1px 1px hsl(0 calc(1 * 0%) 0% / 0.3);
	}

	.discord-media-attachment-playback-control::before {
		background-color: hsl(210 calc(1 * 9.3%) 78.8% / 0.3);
		left: -3px;
		border-radius: 3px 0 0 3px;
		content: '';
		position: absolute;
		top: 0;
		height: 100%;
		width: 3px;
		z-index: 1;
	}

	input[type='range'].discord-media-attachment-playback-control::-webkit-slider-runnable-track {
		width: 2.47264%;
		height: 100%;
		cursor: pointer;
		opacity: 1;
		background: linear-gradient(to right, hsl(199 100% calc(1 * 69%) / 1) var(--buffered-width));
	}

	input[type='range'].discord-media-attachment-playback-control::before {
		position: absolute;
		content: '';
		top: 0;
		width: var(--seek-before-width);
		height: 100%;
		z-index: 3;
		background-color: hsl(199 100% calc(1 * 69%) / 1);
		cursor: pointer;
	}

	input[type='range'].discord-media-attachment-playback-control::-webkit-slider-thumb {
		position: relative;
		cursor: pointer;
		border-radius: 3px;
		width: auto;
		height: 18px;
		line-height: 18px;
		text-align: center;
		font-weight: 600;
		font-size: 12px;
		color: hsl(0 calc(1 * 0%) 97.6% / 1);
		opacity: 1;
		transition: opacity.2s ease-out;
		pointer-events: none;
		-webkit-appearance: none;
		box-sizing: content-box;
		background-color: hsl(0 calc(1 * 0%) 0% / 1);
		margin: -5px 0 0 0;
		z-index: 4;
	}

	input[type='range'].discord-media-attachment-playback-control:active::-webkit-slider-thumb {
		transform: scale(1.2);
		filter: brightness(85%);
	}

	input[type='range'].discord-media-attachment-playback-control::-moz-range-track {
		width: 2.47264%;
		height: 100%;
		cursor: pointer;
		opacity: 1;
		background: linear-gradient(to right, hsl(199 100% calc(1 * 69%) / 1) var(--buffered-width));
	}

	input[type='range'].discord-media-attachment-playback-control::-moz-range-progress {
		background-color: hsl(199 100% calc(1 * 69%) / 1);
	}

	input[type='range'].discord-media-attachment-playback-control::-moz-focus-outer {
		border: 0;
	}

	input[type='range'].discord-media-attachment-playback-control::-moz-range-thumb {
		border-radius: 50%;
		position: relative;
		cursor: pointer;
		line-height: 18px;
		text-align: center;
		font-weight: 600;
		font-size: 12px;
		opacity: 1;
		transition: opacity.2s ease-out;
		pointer-events: none;
		-webkit-appearance: none;
		box-sizing: content-box;
		background: #007db5;
		margin: -5px 0 0 0;
	}

	input[type='range'].discord-media-attachment-playback-control:active::-moz-range-thumb {
		transform: scale(1.2);
		filter: brightness(85%);
	}
`;var ds=F`
	.discord-media-attachment-flex {
		display: flex;
	}

	.discord-media-attachment-flex-container {
		justify-content: flex-end;
		align-items: center;
		flex-direction: column;
		display: flex;
		position: relative;
	}

	.discord-media-attachment-button-slider {
		margin-bottom: 4px;
		margin-left: -4px;
		position: absolute;
		bottom: calc(100% + 16px);
		left: -78px;
		right: 0;
		height: 50px;
		opacity: var(--volume-slider-opacity);
		-webkit-app-region: no-drag;
	}

	.discord-media-attachment-volume-vertical {
		display: flex;
		align-items: center;
		transform-origin: top;
		transform: rotate(270deg);
		height: 54px;
		width: 140px;
	}

	.discord-media-attachment-button {
		cursor: pointer;
		line-height: 0;
		width: auto;
		background: transparent;
		color: currentColor;
		border: 0;
		padding: 0;
		margin: 0;
		position: relative;
		display: flex;
		justify-content: center;
		align-items: center;
		box-sizing: border-box;
		border-radius: 3px;
		font-size: 14px;
		font-weight: 500;
		-webkit-user-select: none;
		-moz-user-select: none;
		user-select: none;
	}

	.discord-media-attachment-button-content {
		--custom-button-link-underline-offset: 1px;
		--button--underline-color: transparent;
		--custom-button-link-underline-width: 1px;
		--custom-button-link-underline-stop: calc(var(--custom-button-link-underline-width) + var(--custom-button-link-underline-offset));

		background-image: linear-gradient(
			to top,
			transparent,
			transparent var(--custom-button-link-underline-offset),
			var(--button--underline-color) var(--custom-button-link-underline-offset),
			var(--button--underline-color) var(--custom-button-link-underline-stop),
			transparent var(--custom-button-link-underline-stop)
		);
	}

	.discord-media-attachment-button-control-icon {
		display: block;
		width: 24px;
		height: 24px;
		padding: 4px;
		cursor: pointer;
		flex: 0 0 auto;
		opacity: 0.6;
	}

	.discord-media-attachment-volume-slider {
		position: relative;
		height: 6px;
		background-color: hsl(210 calc(1 * 9.3%) 78.8% / 0.3);
		width: 88px;
	}

	.discord-media-attachment-volume-slider:hover {
		box-shadow: 0 1px 1px hsl(0 calc(1 * 0%) 0% / 0.3);
	}

	.discord-media-attachment-volume-slider::before {
		background-color: hsl(210 calc(1 * 9.3%) 78.8%/0.3);
		left: 0px;
		border-radius: 3px 0 0 3px;
		content: '';
		position: absolute;
		top: 0;
		height: 6px;
		width: 100%;
		z-index: 3;
	}

	input[type='range'].discord-media-attachment-volume-slider::-webkit-slider-runnable-track {
		background-color: hsl(210 calc(1 * 9.3%) 78.8%/0.3);
		height: 2.47264%;
		width: 100%;
		cursor: grab;
		border-radius: 8px;
	}

	input[type='range'].discord-media-attachment-volume-slider::-webkit-slider-thumb {
		position: relative;
		bottom: 8px;
		z-index: 4;
	}

	input[type='range'].discord-media-attachment-volume-slider:active::-webkit-slider-thumb {
		transform: scale(1.2);
		filter: brightness(85%);
	}
`;class Hr extends $i{host;element;prevData={};eventData={};render(t){return ye}update(t,[i]){if(this.element!==t.element)this.element=t.element;this.host=t.options?.host??this.element,this.apply(i),this.groom(i),this.prevData={...i}}apply(t){if(!t)return;let{prevData:i,element:s}=this;for(let[e,a]of Object.entries(t)){if(a===i[e])continue;let u=e.slice(1);switch(e[0]){case"@":this.eventData[u]=a,this.applyEvent(u,a);break;case".":s[u]=a;break;case"?":if(a)s.setAttribute(u,"");else s.removeAttribute(u);break;default:if(a===null)s.removeAttribute(e);else s.setAttribute(e,String(a));break}}}groom(t){let{prevData:i,element:s}=this;if(!i)return;for(let[e,a]of Object.entries(i)){let u=e.slice(1);if(!t||!(e in t)&&s[u]===a)switch(e[0]){case"@":this.groomEvent(u,a);break;case".":s[u]=void 0;break;case"?":s.removeAttribute(u);break;default:s.removeAttribute(e);break}}}applyEvent(t,i){let{prevData:s,element:e}=this;if(this.eventData[t]=i,s[t])e.removeEventListener(t,this,i);e.addEventListener(t,this,i)}groomEvent(t,i){let{element:s}=this;Reflect.deleteProperty(this.eventData,t),s.removeEventListener(t,this,i)}handleEvent(t){let i=this.eventData[t.type];if(typeof i==="function")i.call(this.host,t);else i.handleEvent(t)}disconnected(){let{eventData:t,element:i}=this;for(let[s,e]of Object.entries(t)){let a=s.slice(1);i.removeEventListener(a,this,e)}}reconnected(){let{eventData:t,element:i}=this;for(let[s,e]of Object.entries(t)){let a=s.slice(1);i.addEventListener(a,this,e)}}}var S=Ot(Hr);var Po=j`
	<path d="M5.688 3.5v.438H5.25v.438h-.438V1.313h-.438V.875h-.436V.438H3.5v6.125h2.625v-.438H5.25v-.438h.438v-.438h.438v-.438h.438V3.5z" fill="#b79cf8"/>
	<path d="M3.063.438v.438h-.438v.438h-.437v3.5h-.875v-.438H.438v1.75h.438v.438h2.625V.438z" fill="#ff7fc0"/>
	<path d="M3.938 0h-.875v.438h.875zm-.875.438h-.438v.438h.438z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875zm-.875.437h-.438v.438h.438zm0 1.75h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.188 5.25H1.75v.438h.438z" fill="#ffa5d3"/>
	<path d="M2.625 5.25h-.437v.438h.438zm-1.75.438H.438v.438h.438zm2.625.438H.875v.438H3.5z" fill="#ff1c90"/>
	<path d="M1.75 5.688h-.437v.438h.438zm-.438-.438H.875v.438h.438zm1.313-.875V3.5h-.437v1.313h.438v1.313h.438v-1.75zm.438-3.5v1.313h-.438v.438h.438v1.313h.438V.875z" fill="#ffa5d3"/>
	<path d="M6.125 3.5h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-3.5.875h-.874v.438h.875zm-.875-.438H.438v.438h.875z" fill="#f0f0f0"/>
	<path d="M.875 5.25v-.875H.438v.875z" fill="#f0f0f0"/>
	<path d="M4.813 1.313h-.438v.438h.438z" fill="#cdbafa"/>
	<path d="M2.625 1.313h-.437v1.313h.438z" fill="#f0f0f0"/>
	<path d="M4.375.438h-.437v.438h.438zm.438.438h-.438v.438h.438zM2.625 4.814h-.437v.438h.438zm3.938 0h-.438v.438h.438zm-.875.438v.438H5.25v.438h.875v-.875zm.438.875v.438H.875v.438h5.688v-.875zM.875 6.125H.438v.438h.438zM7 3.062H5.687V3.5H7zm-5.687.876H0v.438h1.313z" fill="#000"/>
	<path d="M.438 6.125V3.938H0v2.188zm6.563-1.313V3.5h-.438v1.313zM2.625.875h-.437v.438h.438zm-.875.438v3.063h-.437v.438h.875V1.313zm3.5 2.188V1.313h-.438v3.063h.438v-.438h.438V3.5z" fill="#000"/>
	<path d="M3.938.875H3.5v.875h.438zm.438 1.75V1.75h-.438V3.5h.438v.438h.438V2.625zm.875 1.75h-.438v.438h.438zm-1.313 0H3.5v1.313h.438zm.875 1.313h-.438v.438h.438zm0-.875h-.438v.438h.438zm.438.438h-.438v.438h.438z" fill="#cdbafa"/>
	<path d="M5.25 6.125v-.438h-.438v.438H3.5v.438h2.625v-.438zm.438-.875H5.25v.438h.438zm.438-.438h-.438v.438h.438z" fill="#816bee"/>
`;function ms(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Po}
	</svg>`}var No=j`
	<path d="M4.375 1.75v-.437h-.437V.438h-.875v.875h-.438v.438h-.437v.438h.438v.438h.438v.438h.875v-.44h.438v-.437h.438V1.75z" fill="#47baff"/>
	<path d="M4.375 5.25v.438h-.437v.875h-.875v-.875h-.438V5.25h-.437v-.438h.438v-.438h.438v-.436h.875v.438h.438v.438h.438v.438z" fill="#ff2c52"/>
	<path d="M3.063 0v.438h.875V0z" fill="#000"/>
	<path d="M3.063.438v.438h.875V.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.625v.438h.875v-.438z" fill="#4282d8"/>
	<path d="M3.063.438h-.438v.875h.438zM.438 3.063H0v.875h.438zm.875 0v-.438H.438v.438zm1.313-1.75h-.438v.438h.438z" fill="#000"/>
	<path d="M2.625 1.75h-.437v.438h.438zm.438-.438h-.438v.438h.438zm0 2.625v.438h.875v-.437z" fill="#f0f0f0"/>
	<path d="M3.063 6.125v.438h.875v-.438zm0-.875h-.438v.438h.438zm-.438-.438h-.437v.438h.438z" fill="#be0351"/>
	<path d="M3.063 4.375h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938 5.688h.438V5.25h-.438zm.438-.438h.438v-.438h-.438zm-.438-.438h.438v-.438h-.438z" fill="#be0351"/>
	<path d="M3.5 1.75h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.375 2.188h-.437v.438h.438zm.438-.438h-.438v.438h.438z" fill="#4282d8"/>
	<path d="M5.25 4.375h.438v-.437h.875v-.875h-.875v-.438H5.25v-.437h-.438v.438h-.438v.438h-.436v.875h.438v.438h.438v.438h.438z" fill="#C7C7C7"/>
	<path d="M6.563 3.063h-.438v.875h.438z" fill="#707070"/>
	<path d="M5.25 2.625v-.437h-.438v.438zm-.438.438v-.438h-.438v.438z" fill="#fff"/>
	<path d="M4.813 4.375v-.437h-.438v.438zm-.438-.438V3.5h-.437v.438zm1.313.438v-.437H5.25v.438zm-.438.438v-.438h-.438v.438z" fill="#707070"/>
	<path d="M1.75 4.375h-.437v-.437H.438v-.875h.875v-.438h.438v-.437h.438v.438h.438v.438h.438v.875h-.44v.438h-.437v.438H1.75z" fill="#C7C7C7"/>
	<path d="M.438 3.938h.438v-.875H.438z" fill="#fff"/>
	<path d="M2.625 3.938h.438v-.875h-.438z" fill="#707070"/>
	<path d="M2.188 2.625v-.437H1.75v.438zm-.438.438v-.438h-.437v.438zm.438.438v-.438H1.75v.438z" fill="#fff"/>
	<path d="M2.625 4.375v-.437h-.437v.438zm-.438.438v-.438H1.75v.438z" fill="#707070"/>
	<path d="M2.188 1.75H1.75v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.439v.438h.438zm.875.438h-.876v.875h.875zm.438.875h-.439v.438h.438zm.438.438h-.438v.438h.438zM1.75 2.188h-.437v.438h.438zm2.188 4.813v-.438h-.875v.438zm-.875-1.313h-.438v.875h.438zM.438 3.938v.438h.875v-.438zm2.188 1.313h-.438v.438h.438zm-.438-.438H1.75v.438h.438zm-.438-.438h-.437v.438h.438zm2.188-3.063h.438V.438h-.438zm2.625 2.625h.438v-.874h-.438zm0-.875v-.437h-.875v.438zM4.375 1.749h.438v-.436h-.438zm.438.438h.438V1.75h-.438zm-.438.438h.438v-.437h-.438zm-.437.438h.438v-.438h-.438zM2.625 4.376h.438v-.438h-.438zm-.438.438h.438v-.438h-.437z" fill="#000"/>
	<path d="M4.813 2.188h.438V1.75h-.438zm.438.438h.438v-.438h-.438zM3.938 6.564h.438v-.875h-.438zm1.75-2.625v.438h.875v-.439zm-1.313 1.75h.438v-.438h-.438zm.438-.438h.438v-.438h-.438zm.438-.438h.438v-.438h-.438z" fill="#000"/>
`;function ps(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${No}
	</svg>`}var Ao=j`
	<path d="M6.125 3.063v-.438h-.438v.438H4.374v-.438h-.436V1.313h.438V.875H3.063v1.75h-.438v.438H.438v.875h.438v.438h.438v-.438h1.313v.438h.438v1.313h-.44v.438h.438v.438h.875v-.438h.438v-.438h-.438V4.376h.438v-.438h1.313v.438h.438v-.438h.438v-.875z" fill="#ffb84b"/>
	<path d="M3.938 0h-.875v.438h.875zM2.625.875H1.313v.438h1.313zm-1.312.438H.875v1.313h.438zm1.75 0h-.438v1.313h.438zm1.313 0h-.438v1.313h.438zm1.75 0h-.438v1.313h.438zM5.688.875H4.375v.438h1.313zm-3.063 1.75H1.313v.438h1.313zm3.063 0H4.375v.438h1.313zM3.063.438h-.438v.438h.438z" fill="#000"/>
	<path d="M2.625 1.313h-.437v.438h.438zm-.437.437H1.75v.438h.438zm3.5-.438H5.25v.438h.438zm-.438.438h-.438v.438h.438zm.438 2.625H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-2.625-.438h-.437v.438h.438zm-.438.438H1.75v.438h.438z" fill="#57595f"/>
	<path d="M4.375.438h-.437v.438h.438zM.438 3.063H0v.875h.438z" fill="#000"/>
	<path d="M2.188 1.75v.438h-.875v.438h1.313V1.75zm3.063 0v.438h-.875v.438h1.313V1.75zM2.188 4.813v.438h-.875v.438h1.313v-.875zm3.063 0v.438h-.875v.438h1.313v-.875z" fill="#35363a"/>
	<path d="M.875 3.938H.438v.438h.438zm0-1.313H.438v.438h.438zM7 3.063h-.438v.875H7z" fill="#000"/>
	<path d="M6.563 3.063h-.438v.875h.438z" fill="#ba3500"/>
	<path d="M.875 3.063H.438v.875h.438z" fill="#f0f0f0"/>
	<path d="M6.563 2.625h-.438v.438h.438zm0 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M6.125 3.938h-.438v.438h.438zm-3.062 0h-.438v.438h.438zm-1.75 0H.875v.438h.438zm3.063 0h-.438v.438h.438z" fill="#ba3500"/>
	<path d="M3.938 6.563h-.875v.438h.875zm-1.313-.875H1.313v.438h1.313zM1.312 4.375H.875v1.313h.438zm1.75 0h-.437v1.313h.438zm1.313 0h-.437v1.313h.438zm1.75 0h-.438v1.313h.438zm-.438 1.313H4.374v.438h1.313zm-3.062-1.75H1.313v.438h1.313zm3.063 0H4.375v.438h1.313z" fill="#000"/>
	<path d="M2.625 3.5H1.313v.438h1.313zm3.063 0H4.375v.438h1.313z" fill="#ba3500"/>
	<path d="M3.063 6.125h-.438v.438h.438zm1.313 0h-.438v.438h.438z" fill="#000"/>
	<path d="M3.938 6.125h-.875v.438h.875z" fill="#ba3500"/>
	<path d="M3.938.438h-.875v.438h.875zm-.875.437h-.438v.438h.438V.438Z" fill="#f0f0f0"/>
	<path d="M4.375 5.688h-.437v.438h.438z" fill="#ba3500"/>
	<path d="M2.188 1.313h-.875v.875h.438V1.75h.438zm3.063 0h-.875v.875h.438V1.75h.438zM2.188 4.376h-.875v.875h.438v-.438h.438zm3.063 0h-.875v.875h.438v-.438h.438z" fill="#d8d8d8"/>
	<path d="M3.938 2.188V1.75H3.5V.875h-.437v1.313zm0 .438H3.5v.438h-.437v.438h-.438v.438h.438v.875h.438v1.313h.438v-1.75H3.5V3.5h.875v-.437h-.437zm2.188.438h-.438v.438h.438zm-3.063-.439h-.438v.438h.438zm-1.75.438H.875v.438h.438zm.875 0H1.75v.438h.438z" fill="#fd6214"/>
`;function fs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ao}
	</svg>`}var Ro=j`
	<path d="M5.688 2.625V1.75H5.25V.438h-.438v.438h-.438v.438h-.436v.438H3.5v.438H1.313v.438H.875v.875H.438v1.75h.438v.438h.438v.438h.438v.438h3.5v-.438h.438v-.438h.438V2.625z" fill="#fd6214"/>
	<path d="M0 3.5v1.75h.438V3.5zm6.563.438v1.313h.438V3.938zm-.438-1.313v1.313h.438V2.625zm-.438-.875v.875h.438V1.75z" fill="#000"/>
	<path d="M6.125 3.938v1.313h.438V3.938zm-.438-1.313v1.313h.438V2.625zm-.438-.875v.875h.438V1.75z" fill="#ba3500"/>
	<path d="M.438 2.625V3.5h.438v-.875zm2.625-1.313h-.438v.438h.438zm.875 0H3.5v.438h.438zM3.5 1.75h-.437v.438h.438zm-2.625.438v.438h.438v-.438zM.437 5.251v.438h.438v-.438zm.438.438v.438h.438v-.438zm.438.438v.438h.438v-.438zm4.813-.875v.438h.438v-.438zm-.438.438v.438h.438V5.69zm-.438.438v.438h.438v-.438zm-3.5.438v.438h3.5v-.438zM1.313 1.75v.438h.438V1.75zm.438-.438v.438h.438v-.437zm.438-.438v.438h.438V.875zm1.75 0v.438h.438V.875zm.438-.438v.438h.438V.438zm.438-.438v.438h.438V0z" fill="#000"/>
	<path d="M4.813.438v.438h.438V.438zm-.438.438v.438h.438V.875zm-.437.437v.438h.438v-.438zM3.5 1.75v.438h.438V1.75zm-1.312-.437v.438h.438v-.438zm-.438.437v.438h.438V1.75zm.875 0v.438h.438V1.75z" fill="#f0f0f0"/>
	<path d="M2.188 1.75v.438h.438V1.75z" fill="#fd6214"/>
	<path opacity=".5" d="M4.813 1.75v.438h.438V1.75zm.438 2.188V3.5h-.438v-.875h-.438v.438h-.437v.438H2.625v-.438h-.437v.875h-.875v.875h.438v.875h.438v.438h2.625v-.438h.438v-.875h.438v-.875z" fill="#fff"/>
	<path d="M1.313 2.188v.438h.438v-.438zm-.438.437V3.5h.438v-.875zm.875.875v.438h.438V3.5z" fill="#f0f0f0"/>
	<path d="M.875 5.25v.438h.438V5.25zm.438.438v.438h.438v-.438zm3.938 0v.438h.438v-.438zm.438-.438v.438h.438V5.25zm-3.938.875v.438h3.5v-.438z" fill="#ba3500"/>
	<path d="M.438 3.5v.875h.438V3.5zm4.375.875h-.438v-.437h-1.75v.438h-.437v.875h.438v.438h1.75v-.438h.438z" fill="#f0f0f0"/>
	<path d="M5.25.438v1.313h.438V.438z" fill="#000"/>
`;function us(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ro}
	</svg>`}var Bo=j`
	<path d="M6.563.875h-.438V.438H4.812v1.313h-.438V.875h-.436V.438h-.875v.438h-.438v.875h-.437V.438H.875v.438H.438v1.75h.438v.438h.875v.438h.438v.875h.438v.438h.438v.438h.875v-.438h.438v-.438h.438V3.5h.438v-.437h.875v-.438h.438z" fill="#ff7fc0"/>
	<path d="M3.938 0h-.875v.438h.875zm-1.75 0H.875v.438h1.313zm3.938 0H4.813v.438h1.313zm.438.438h-.438v.438h.438zm.438.438h-.438v1.75h.438zM4.377.438h-.439v.438h.438v.875h.438V.438zm-2.189 0v1.313h.438V.875h.438V.438zm-1.313 0H.438v.438h.438zM.438.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm.875.438H.875v.438h.875zm4.375 0h-.875v.438h.875zm.438-.438h-.438v.438h.438zM5.251 3.938V3.5h-.438v.875h1.75v-.437zM1.75 3.5v.438H.438v.438h1.75V3.5zm-1.313.875H0v1.75h.438zm.438 1.75H.438v.438h.438zm5.25.438H.875v.438h5.25zm.438-.438h-.438v.438h.438zm.438-1.75h-.438v1.75h.438zm-4.376 0h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-.875.875h-.876v.438h.875z" fill="#000"/>
	<path d="M4.813 4.375v.438h-.438v.438h-.437v.438h-.875v-.438h-.438v-.438h-.437v-.438H.438v1.75h.438v.438h5.25v-.438h.438v-1.75z" fill="#6be473"/>
	<path d="M1.75 5.25h-.437v.438h.438zm-.438-.438H.875v.438h.438zM5.25 6.125v-.438h-.438v.438h-.874v-.438h-.875v.438h-.875v-.438H1.75v.438H.875v.438h5.25v-.438zm.438-.875H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438.875h-.438v.438h.438z" fill="#008456"/>
	<path d="M2.625 3.938h-.437v.438h.438zm.438.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438-.875h-.438v.438h.438zm.875-.438h-.438v.438h.438zm.438-.875h-.438v.875h.438zM3.94 4.813h-.877v.438h.875z" fill="#ff1c90"/>
	<path d="M4.375 5.25h-.437v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-4.813.001v.875h.438v-.438h1.313v-.438zm.438-3.5H.438v.875h.438zM2.189.437H.875v.438h1.313zm.875.438h-.439v.438h.438zm.875-.438h-.876v.438h.875zm1.313 0h-.438v.875h.438V.875h.875V.438z" fill="#f0f0f0"/>
`;function gs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Bo}
	</svg>`}var Uo=j`
	<path d="M3.063.875v.438h.875V.875zm.875-.438v.438h1.75V.438zm1.75.438v.438h.438V.875zm.438.438v.438h.438v-.438zm.438.438v2.188h.438V1.75zm-.438 2.188v.875h.438v-.876zm-.438.875v.438h.438v-.438zm-.875.438v.438h.875v-.438zm-.875.438v.438h.875V5.69zm-.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M6.563 1.75h-.438v-.437h-.438V.875H3.938v.438h-.875V.875h-1.75v.438H.875v.438H.438v2.188h.438v.875h.438v.438h.875v.438h.875v.438h.875V5.69h.875v-.438h.875v-.438h.438v-.876h.438z" fill="#ff7fc0"/>
	<path d="M6.563 1.75h-.438v2.188h.438zm-.438 2.188h-.438v.875h.438zm-4.812 0H.875v.875h.438zm4.375.875h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875z" fill="#ff1b90"/>
	<path d="M1.313.438v.438h1.75V.438zM.875.875v.438h.438V.875zm-.437.438v.438h.438v-.438zM0 1.75v2.188h.438V1.75zm.438 2.188v.875h.438v-.875zm.438.875v.438h.438v-.438zm.438.438v.438h.875v-.438zm.875.438v.438h.875v-.438z" fill="#000"/>
	<path d="M1.313.875v.438h1.75V.875zm2.625 0v.438h1.75V.875zm-.875.438v.438h.875v-.438z" fill="#f0f0f0"/>
	<path opacity=".6" d="M4.813 2.625v-.437h-.875v.438h-.875v-.438h-.875v.438H1.75v1.313h.438v.438h.879v.438h.875v-.438h.871v-.439h.438V2.625z" fill="#fff"/>
	<path d="M5.688 1.313v.438h.438v-.438zm-4.813 0v.438h.438v-.438zm.438.438v.438h.438V1.75zM.438 1.75v.875h.438V1.75z" fill="#f0f0f0"/>
`;function vs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Uo}
	</svg>`}var Fo=j`
	<path d="M6.125 2.625v.438H4.812v-.438h-.438v-.437h-.436V.875h.438V.438H.438v.438h.875v.438h.438v.438h.875v.875h-.438v.438H1.75v.875h-.437v.875H.875v.875H.438v.875h1.313v-.438h.875v-.438h.438v-.438h.438v-.438h.875v-.438h.438v-.437h.438v.438h.438v.438h.438v.438h.438V2.625z" fill="#ffe361"/>
	<path d="M6.125 0H4.812v.438h1.313zM1.75 6.563H.438v.438h1.313zm.875-.438H1.75v.438h.875zM1.313.875H.438v.438h.875zm.438.875v.438h.438v.438h.438V1.75zm0 1.313h-.438v.875h.438zm-.438.875H.875v.875h.438zm-.438.875H.438v.875h.438zm-.438.875H0v.875h.438zm3.938-.875H3.5v.438h.875zm0-4.813H.438v.438h3.938z" fill="#000"/>
	<path d="M4.375.438H.438v.438h3.938z" fill="#f0f0f0"/>
	<path d="M6.125 2.625H4.812v.438h1.313zM4.812.437h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813.875h-.438v.875h.438zM6.126.437H4.813v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.125 2.188H4.812v.438h1.313z" fill="#ba3500"/>
	<path d="M.438.438H0v.438h.438zm1.313.875h-.438v.438h.438zm.438 1.313H1.75v.438h.438zM6.564.438h-.438v.438h.438zm.438.438h-.438v1.313h.438z" fill="#000"/>
	<path d="M6.563.875h-.438v1.313h.438z" fill="#ba3500"/>
	<path d="M7 2.625h-.438V5.25H7z" fill="#000"/>
	<path d="M6.563 2.625h-.438V5.25h.438z" fill="#ffb84b"/>
	<path d="M6.563 2.188h-.438v.438h.438zM4.375.875h-.437v1.313h.438zm.438 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813 1.75h-.438v.438h.438z" fill="#ba3500"/>
	<path d="M3.063 5.688h-.438v.438h.438z" fill="#000"/>
	<path d="M4.375 3.063v.438h-.437v.438H3.5v.438h-.437v.438h-.438v.438h-.437v.438H1.75v.438h.875v-.438h.438v-.438h.438v-.438h.875v-.438h.438V3.063zM1.75 6.126h-.437v.438h.438z" fill="#ffb84b"/>
	<path d="M3.5 5.25h-.437v.438h.438z" fill="#000"/>
	<path d="M2.188 3.063H1.75v.438h.438zm.438-.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.188h-.438v.438h.438zm.438-.438h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M2.625 3.5h-.437v.438h.438zm-.875.438h-.437v.438h.438zm-.438.875H.875v.438h.438zm-.438.875H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.813 4.375h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438z" fill="#000"/>
	<path d="M6.125.875H4.812v1.313h1.313z" fill="#fd6214"/>
`;function _s(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Fo}
	</svg>`}var qo=j`
	<path d="M6.563 0.876V0.437H3.937v0.437H1.313v2.187H0.437v2.187h5.25v-2.186h0.876z" fill="#bcef42"/>
	<path d="M4.813 5.687v-0.437H2.187v0.437z" fill="#7fb134"/>
	<path d="M6.563 0.876V0.437H3.937v0.437zm-2.626 0.437V0.876H2.187v0.437z" fill="#fff"/>
	<path d="M1.313 4.813v0.437h0.876v-0.437zm4.376 -0.437h-0.437v0.876h0.437zm0.876 -2.187h-0.437v0.876h0.437zm-0.437 0.876h-0.437v1.313h0.437z" fill="#7fb134"/>
	<path d="M7 0.437h-0.437v2.626H7z" fill="#000"/>
	<path d="M1.313 3.937H0.876v2.626h0.437z" fill="#4a8359"/>
	<path d="M6.563 0H3.937v0.437h2.626zM4.813 5.687H2.187v0.437h2.626zM3.937 0.437H2.187v0.437h1.75zM2.187 0.876h-0.874v0.437h0.876zm-0.874 0.437H0.876v0.876h0.437zM0.437 3.063H0v2.187h0.437v1.313h0.437V5.25H0.437zh0.437v-0.876H0.437zm5.25 2.187h-0.876v0.437h0.876zm0.437 -0.876h-0.437v0.876h0.437zh0.437V3.063h-0.437zM1.75 5.687h0.437v-0.437h-0.874v1.313h0.437zm-0.437 0.876H0.876V7h0.437z" fill="#000"/>
	<path d="M0.876 3.063h0.437v-0.876H0.876zm-0.438 0.874h0.437v-0.874H0.437zm1.75 -2.626h-0.874v0.876h0.437v-0.437h0.437z" fill="#fff"/>
	<path d="M1.75 3.5h0.876v-0.437h-0.876zm0.876 -0.437h0.876v-0.437h-0.876zm0.876 -0.437h0.876v-0.438H3.5zm0.876 -0.437h0.437v-0.438h-0.437zm0.437 -0.437h0.437v-0.438H4.814z" fill="#4a8359"/>
	<path d="M2.187 1.75v0.437h0.437v-0.437z" fill="#fff"/>
	<path d="M1.313 3.5v0.437h0.437V3.5z" fill="#4a8359"/>
`;function bs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${qo}
	</svg>`}var Wo=j`
	<path d="M2.188 2.625H1.75v.438H.875v.875H3.5v.875h-.437v.438h-.438v.438h-.437v.438H1.75v.438h.875v-.438h.438v-.438h.438v-.438h.438v-.438h.875v-.438h.438v-.437h.875v-.875H3.063v-.438h.438v-.437h.438V1.75h.438v-.437H3.5v.438h-.437v.438h-.875z" fill="#ffe361"/>
	<path d="M.438 3.063H0v.875h.438z" fill="#000"/>
	<path d="M.875 3.063H.438v.875h.438z" fill="#f0f0f0"/>
	<path d="M7 3.063h-.438v.875H7zm-5.687-.438H.438v.438h.875zm1.313-.875H1.75v.438h.875zm-.876.438h-.437v.438h.438z" fill="#000"/>
	<path d="M1.75 2.625h-.437v.438h.438zm.438-.438H1.75v.438h.438zm.438.438h-.438v.438h.438zm.438-.875h-.439v.438h.438zm.438-.438h-.439v.438h.438zm0 3.063h-.439v.438h.438zm-.438.438h-.439v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438H1.75v.438h.438zm-.438.438h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M5.25.875h-.438v.438h.438zm.438 3.063H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-.875.438h-.437v.438h.438zm-.438.438H3.5v.438h.438zm2.625-1.75h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M6.563 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.813 1.313h-.438v.438h.438zm-.438.438h-.437v.438h.438zm-.437.437H3.5v.438h.438zm-.438.437h-.437v.438h.438z" fill="#ffb84b"/>
	<path d="M4.375.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938.875h-.875v.438h.875zm-.875.438h-.438v.438h.438zM5.688 0H4.375v.438h1.313z" fill="#000"/>
	<path d="M5.688.438H4.375v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.563 2.625H3.5v.438h3.063zM4.375.437h-.437v.438h.438zm1.75 0h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.435v.438h.438zm2.188 1.75h-.875v.438h.875zm-1.313.875h-.875v.438h.875zm.438-.438h-.438v.438h.438zm-1.75 1.313h-.873v.438h.875zm.438-.438h-.436v.438h.438zm-1.75 1.313H1.313v.438h1.313zm.875-2.625H.438v.438h3.063zm-.438 2.188h-.436v.438h.438zm-1.75 0H.875v.438h.438zm.438-.438h-.436v.438h.438zm.438-.438H1.75v.438h.438zm.438-.438h-.437v.438h.438zm.438-.438h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813.875h-.438v.438h.438z" fill="#ffe361"/>
`;function ys(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Wo}
	</svg>`}var Zo=j`
	<path d="M6.125 1.75v-.437H5.25V.438H3.5v.438h-.437v.438h-.438V.875H1.313v.438H.875v1.75H.438v1.313h.438v-.438h.438V3.5h2.188v-.875h.438v-.437h2.188v.438h.438V1.75z" fill="#b79cf8"/>
	<path d="M3.938 2.625v.438H3.5v.875h.438v.875h.875v.438h1.313v-.438h.438V2.625z" fill="#9af4dc"/>
	<path d="M1.75 4.375v1.75h.438v.438h1.313v-.438h.438v-1.75z" fill="#9af4dc"/>
	<path d="M3.5 6.125H2.188v.438h1.313zm2.625-1.313H4.812v.438h1.313zm.438-.438h-.438v.438h.438zM3.938 5.687H3.5v.438h.438z" fill="#6c9ca6"/>
	<path d="M3.938 3.063H3.5v.438h.438zm.875.438h-.438v.438h.438zm1.313-.875H3.938v.438h2.188z" fill="#f0f0f0"/>
	<path d="M3.5.438h-.437v.438h.438zm3.063.875h-.438v.438h.438zm-.438 2.188h-.438v.875h.438zm-2.187-.876H3.5v.438h.438z" fill="#000"/>
	<path d="M3.938 2.188H3.5v.438h.438z" fill="#816bee"/>
	<path d="M1.313 3.938H.875v.438h.438zm1.75 1.75h-.438v.438h.438zm-.438-.438h-.437v.438h.438z" fill="#000"/>
	<path d="M2.625 5.25h-.437v.438h.438zm3.063-.875H5.25v.438h.438zm-.438-.438h-.438v.438h.438zM2.187 6.125H1.75v.438h.438zm1.75 0H3.5v.438h.438zM.874 4.375H.438v.438h.438zm.438 1.75H.875v.438h.438zm-.438.438H.438v.438h.438zM6.563 1.75v.875h-.438v.438h.438v1.75h.438V1.75zM5.688.875V.438H5.25v.875h.875V.875zM2.625.438H1.313v.438h1.313zm3.063 2.625H4.375v.438h1.313zM3.063 4.376H1.75v.438h1.313zm.438 2.188H2.188v.438h1.313zM3.063.875h-.438v.438h.438zm-1.75 0H.875v.438h.438z" fill="#000"/>
	<path d="M2.625.875H1.313v.438h1.313zm.438.438h-.438v.438h.438zm-1.313.875h-.437v.438h.438zm-.875.875H.438v.438h.438zm.438-1.75H.875v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.125 5.25H4.812v.438h1.313zm-1.75-.438V3.5h-.437v.438H3.5v.438h.438v1.75h.438v-.875h.438v-.438zm2.188 0h-.438v.438h.438zM.875 1.313H.438v1.75h.438zm-.437 1.75H0v1.313h.438zm1.313 1.75h-.438v1.313h.438zm1.75 0h-.438v.875h.438zm-3.063 0H0v1.75h.438zM5.25 0H3.5v.438h1.75z" fill="#000"/>
	<path d="M3.5.875h-.437v.438h.438zM5.25.437H3.5v.438h1.75z" fill="#f0f0f0"/>
	<path d="M6.125 2.188H3.938v.438h2.188z" fill="#000"/>
	<path d="M6.125 1.75v-.437h-.438v.438H3.938v.438h2.188v.438h.438V1.75z" fill="#816bee"/>
	<path d="M2.188 4.813H1.75v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063 2.625v.438h-1.75v.438h2.188v-.876z" fill="#816bee"/>
	<path d="M3.063 3.063v.438h-1.75v.438h2.188v-.876z" fill="#000"/>
	<path d="M1.313 3.5H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#816bee"/>
	<path d="M1.313 3.938v.438H.875v.438H.438v1.75h.438v-.438h.438V4.813h.438v-.438h1.75v-.437z" fill="#9af4dc"/>
	<path d="M1.313 4.375H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.313 5.688H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#6c9ca6"/>
	<path d="M3.5 3.938H1.313v.438h2.188z" fill="#f0f0f0"/>
`;function xs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Zo}
	</svg>`}var Yo=j`
	<path d="M6.125 2.188v-.875h-.438V.875h-.438V.438h-.875v.438h.438v.438h.438v1.75h-.438v.438h-.438v.438H2.625V3.5h-.437v-.437H1.75v-1.75h.438V.875h.438V.438H1.75v.438h-.437v.438H.875v.875H.438v2.625h.438v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h.438V2.188z" fill="#b79cf8"/>
	<path d="M2.625 0H1.75v.438h.875zM.875 1.313H.438v.875h.438zm1.313 0H1.75v1.75h.438zm2.188 2.188H2.625v.438h1.75z" fill="#000"/>
	<path d="M4.375 3.938h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M.438 2.188H0v2.625h.438zm4.375 4.375H2.188v.438h2.625z" fill="#000"/>
	<path d="M.875 4.375H.438v.438h.438zm4.813.875h-.875v.438H2.188V5.25h-.875v-.438H.875v.875h.438v.438h.875v.438h2.625v-.438h.875v-.438h.438v-.875h-.438zm.875-.875h-.438v.438h.438z" fill="#816bee"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438z" fill="#000"/>
	<path d="M2.625.438H1.75v.438h.875zM1.75.875h-.437v.438h.438zm-.437.438H.875v.438h.438zm-.438.875H.438v.438h.438zm.438.438H.875v.438h.438zm.875.438H1.75v.438h.438zm.438.438h-.438v.438h.438zm2.625-.438h-.438v.438h.438zM4.813.439h-.438v.438h.438zm0 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.063.438h-.438v.438h.438zm-.438.437h-.437v.438h.438zm0 2.188h-.437v.438h.438zm-1.75 1.75H.438v.875h.438zm.438.875H.875v.438h.438zM5.251 0h-.875v.438h.875zm.438 6.125h-.875v.438h.875zm-3.5 0h-.876v.438h.875zm4.374-4.812h-.438v.875h.438zm-1.313 0h-.438v1.75h.438zM7 2.188h-.438v2.625H7zM5.687.438h-.438v.438h.438zm.438.438h-.438v.438h.438zM4.375.438h-.437v.438h.438zm.438.438h-.438v.438h.438zm0 2.188h-.438v.438h.438zm1.75 1.75h-.438v.875h.438zm-.438.875h-.438v.438h.438z" fill="#000"/>
	<path d="M2.188.875H1.75v.438h.438z" fill="#b79cf8"/>
`;function zs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Yo}
	</svg>`}var Qo=j`
	<path d="M4.813 5.25v-.875h-.438v-.437h-1.75v.438h-.437v.875H1.75v1.313h3.5V5.251z" fill="#ffe361"/>
	<path d="M6.125 1.313V.875H5.25V.438h-3.5v.438H.875v.438H.438v2.625h.438v.438h.875v-.439h3.5v.438h.875v-.438h.438V1.313z" fill="#ff2c52"/>
	<path d="M5.25 0h-3.5v.438h3.5z" fill="#000"/>
	<path d="M5.25.438h-3.5v.438h3.5zm-3.5.437H.875v.438h.875zm4.375 0H5.25v.438h.875z" fill="#fff"/>
	<path d="M5.25 6.563h-3.5v.438h3.5zM.438 1.313H0v2.625h.438zM1.751.438H.875v.438h.875z" fill="#000"/>
	<path d="M.875 3.063v-1.75H.438v2.625h.875v-.875z" fill="#fff"/>
	<path d="M6.563 1.313h-.438v2.625h.438z" fill="#be0351"/>
	<path d="M6.563 2.625h-.875V3.5h.875zM5.25.875h-.875v.875h.875z" fill="#fff"/>
	<path opacity=".5" d="M6.563 2.625h-.438V3.5h.438z" fill="#be0351"/>
	<path d="M4.375 3.063h-1.75v.438h1.75zm.875.438h-.875v.438h.875zM2.625 3.5H1.75v.438h.875z" fill="#be0351"/>
	<path d="M2.625 4.375h-.437v.875h.438z" fill="#fff"/>
	<path d="M4.813 4.375h-.438v.875h.438zm0 .875v.875H1.75v.438h3.5V5.25z" fill="#ffb84b"/>
	<path d="M2.188 5.25H1.75v.875h.438z" fill="#fff"/>
	<path d="M1.75 3.938H.875v.438h.875zm4.375 0H5.25v.438h.875z" fill="#be0351"/>
	<path d="M3.5 2.625h-.875V3.5H3.5z" fill="#fff"/>
	<path opacity=".5" d="M3.5 3.063h-.875v.438H3.5z" fill="#be0351"/>
	<path d="M4.375 3.5h-1.75v.438h1.75z" fill="#000"/>
	<path d="M4.375 3.938h-1.75v.438h1.75z" fill="#fff"/>
	<path d="M.875.875H.438v.438h.438z" fill="#000"/>
	<path d="M2.188 1.313H1.75v.438h.438z" fill="#fff"/>
	<path d="M1.75 5.25h-.437v1.313h.438zm.438-.875h.438v-.437H1.75v.438H.875v.438h.875v.438h.438zM.875 3.938H.438v.438h.438zM7 1.313h-.438v2.625H7zM6.125.438H5.25v.438h.875zm.438.438h-.438v.438h.438zm-.438 3.5H5.25v-.438h-.875v.438h.438v.875h.438v1.313h.438V5.251h-.438v-.438h.875zh.438v-.438h-.438z" fill="#000"/>
`;function ws(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Qo}
	</svg>`}var Go=j`
	<path d="M6.125 3.063v-.438H5.25v-.437h-.438V1.75h-.438V.875h-.436V.438h-.875v.438h-.438v.875h-.437v.438H1.75v.438H.875v.438H.438v.875h.438v.438h.875v.438h.438v.438h.438v.875h.438v.438h.875v-.438h.438v-.875h.438v-.438h.438v-.438h.875v-.44h.438v-.875z" fill="#47baff"/>
	<path d="M4.813 3.063h-.875v-.438h-.875v.438h-.875v.875h.875v.438h.875v-.438h.875z" fill="#b5e3ff"/>
	<path d="M1.313 0H.438v.438h.875zm.875.438h-.875v.438h.875zm-.438 1.75H.875v.438h.875zM.438.438H0v.875h.438z" fill="#000"/>
	<path d="M1.313.438H.438v.875h.438V.875h.438z" fill="#f0f0f0"/>
	<path d="M.438 3.063H0v.875h.438zM7.001.438h-.438v.875h.438zm-.438.875h-.438v.875h.438zm-5.688 0H.438v.875h.438zm1.75-.438h-.437v.875h.438zm2.188 0h-.438v.875h.438zM3.063.438h-.438v.438h.438z" fill="#000"/>
	<path d="M3.063.875h-.438v.438h.438zm.438.438h-.438v.438h.438zm-1.313.875H1.75v.438h.438zm-.875.437H.875v.438h.438zm-.438.438H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.313 6.563v-.438h.875V5.25H1.75v-.438H.875v.875H.438v.875z" fill="#b79cf8"/>
	<path d="M.875 5.688H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.188 1.75H1.75v.438h.438z" fill="#000"/>
	<path d="M2.188.875H.875v1.313h.875V1.75h.438zm3.938 1.313V.875H4.813v.875h.438v.438z" fill="#b79cf8"/>
	<path d="M2.188.875H1.75v.875h.438zm-.438.875h-.437v.438h.438zm4.375-.438h-.438v.875h.438zm.438-.438h-.438v.438h.438z" fill="#816bee"/>
	<path d="M5.688 6.563v-.438h-.875V5.25h.438v-.438h.875v.875h.438v.875z" fill="#b79cf8"/>
	<path d="M6.563 5.688h-.438v.438h.438zm-.438-.875h-.438v.438h.438z" fill="#816bee"/>
	<path d="M.875 2.625H.438v.438h.438zM7 3.063h-.438v.875H7zm-.438-.438h-.438v.438h.438zM4.374.437h-.436v.438h.438zm.875 1.313h-.438v.438h.438zM3.938 0h-.875v.438h.875z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875zm0 2.625h-.875v.875h.875zM6.563.438h-.875v.438h.875zm-.875.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 2.188h-.875v.438h.875zm0 2.188h-.875v.438h.875zM6.563.001h-.875v.438h.875zm-.875.438h-.875v.438h.875zm.438 1.75h-.875v.438h.875zM1.313 6.563H.438v.438h.875zm.875-.438h-.875v.438h.875zm-.438-1.75H.875v.438h.875zM.437 5.688H0v.875h.438zm6.563 0h-.438v.875H7zm-.438-.875h-.438v.875h.438zm-5.687 0H.438v.875h.438zm1.75.438h-.437v.875h.438zm2.188 0h-.438v.875h.438zm-1.75.875h-.438v.438h.438zm-.875-1.313H1.75v.438h.438z" fill="#000"/>
	<path d="M2.188 5.25H1.75v.875h.438zm-.438-.438h-.437v.438h.438z" fill="#816bee"/>
	<path d="M.875 3.938H.438v.438h.438zm1.313-.875H1.75v.875h.438zm.875-.438h-.875v.438h.875zm0 1.313h-.875v.438h.875zm2.188-.875h-.438v.875h.438zm-.438-.438h-.875v.438h.875zm0 1.313h-.875v.438h.875zm1.75 0h-.438v.438h.438z" fill="#000"/>
	<path d="M6.563 3.063h-.438v.875h.438zm-.438-.438h-.438v.438h.438zm0 1.313h-.438v.438h.438zm-.875 0h-.438v.438h.438zm-1.313.875h-.874v.438h.875zm.438-.438h-.437v.438h.438zm-1.313 0h-.437v.438h.438zm.875 1.75h-.874v.438h.875zm.438-.438h-.437v.438h.438zm-1.313 0h-.437v.438h.438zm-.874-1.749H1.75v.438h.438zM.875 3.5H.438v.438h.438zm.438.438H.875v.438h.438z" fill="#4282d8"/>
	<path d="M4.375 6.125h-.437v.438h.438zm.875-1.313h-.438v.438h.438zm-1.313 1.75h-.874V7h.875zm2.625 0h-.875V7h.875zm-.875-.438h-.875v.438h.875zm.438-1.75H5.25v.438h.875z" fill="#000"/>
`;function ks(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Go}
	</svg>`}var Jo=j`
	<path d="M3.938.438h-.875v1.75h.875zm.875 2.625v-.438h-.438v-.437h-1.75v.438h-.437v.438H.438v.875h1.75v.438h.438v.438h.438v1.75h.875v-1.75h.438v-.438h.438v-.439h1.75v-.875z" fill="#bcef42"/>
	<path d="M1.75 0h-.437v.438h.438zm.875 2.188h-.437v.438h.438zm2.188 0h-.438v.438h.438zM5.688 0H5.25v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zm.438.438h-.438v.438h.438zM3.938 0h-.875v.438h.875z" fill="#000"/>
	<path d="M3.938.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 1.313h-.875v.438h.875zm0 .438h-.875v.438h.875z" fill="#7fb134"/>
	<path d="M3.938 5.25h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M3.938 6.125h-.875v.438h.875zm0-1.313h-.875v.438h.875z" fill="#7fb134"/>
	<path d="M3.938 2.625h-.875v.438h.875zm0 1.313h-.875v.438h.875zm.438-.875h-.438v.875h.438z" fill="#000"/>
	<path d="M5.25 3.063h-.438v.875h.438z" fill="#7fb134"/>
	<path d="M3.063 3.063h-.438v.875h.438z" fill="#000"/>
	<path d="M2.625 2.625h-.437V3.5h.438z" fill="#f0f0f0"/>
	<path d="M1.313.438H.875v.438h.438z" fill="#000"/>
	<path d="M1.313.438v.438H.875v.438H.438v.438h1.313V.438z" fill="#6be473"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.75 1.313H.438v.438h1.313z" fill="#008456"/>
	<path d="M5.25 5.25v1.313h.438v-.438h.438v-.438h.438v-.438zm-4.812 0v.438h.438v.438h.438v.438h.438V5.251z" fill="#6be473"/>
	<path d="M1.75 5.25H.438v.438h1.313z" fill="#f0f0f0"/>
	<path d="M1.313 5.688v.875h.438v-.875z" fill="#008456"/>
	<path d="M6.125 1.313V.875h-.438V.438h-.438v1.313h1.313v-.438z" fill="#6be473"/>
	<path d="M5.688.438H5.25v.438h.438zm0 2.625H5.25v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.563 3.5H5.25v.438h1.313z" fill="#7fb134"/>
	<path d="M6.563 1.313H5.25v.438h1.313z" fill="#008456"/>
	<path d="M.875.875H.438v.438h.438zM3.063.437h-.438v1.75h.438zm1.313 0h-.438v1.75h.438zm2.625 2.625h-.438v.875h.438zm-.438-.438h-1.75v.438h1.75zm0 1.313h-1.75v.438h1.75zM.438 3.063H0v.875h.438zm1.75-.438H.438v.438h1.75z" fill="#000"/>
	<path d="M1.75 3.063H.438v.875h.438V3.5h.875z" fill="#f0f0f0"/>
	<path d="M2.188 3.938H.438v.438h1.75zM.438 1.313H0v.438h.438zm1.313 5.25h-.438v.438h.438zm.875-2.188h-.438v.438h.438z" fill="#000"/>
	<path d="M1.75 3.5h-.437v.438h.438zm.438-.438H1.75v.875h.438z" fill="#7fb134"/>
	<path d="M2.188 3.063H1.75v.875h.438z" fill="#3f581a"/>
	<path d="M4.375 4.375h-1.75v.438h1.75z" fill="#7fb134"/>
	<path d="M4.375 2.188h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M4.813 4.375h-.438v.438h.438z" fill="#000"/>
	<path d="M4.813 3.938h-.438v.438h.438z" fill="#7fb134"/>
	<path d="M5.688 6.563H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438zM3.939 6.562h-.876V7h.875zm-2.625-.438H.875v.438h.438zm-.438-.438H.438v.438h.438zm2.188-.875h-.439v1.75h.438zm1.313 0h-.439v1.75h.438zM1.75 1.75H.438v.438h1.75V.438H1.75zm3.5 0V.438h-.438v1.75h1.75V1.75z" fill="#000"/>
	<path d="M.438 4.813v.438h1.313v1.313h.438v-1.75zm4.375 0v1.75h.438V5.25h1.313v-.438zM.438 5.25H0v.438h.438z" fill="#000"/>
	<path d="M5.688 6.125H5.25v.438h.438zm.438-.438h-.438v.438h.438zm.438-.438h-.438v.438h.438z" fill="#008456"/>
	<path d="M5.688 5.25H5.25v.438h.438z" fill="#f0f0f0"/>
	<path d="M3.938 3.063h-.875v.875h.875z" fill="#7fb134"/>
	<path d="M3.938 1.75h-.875v.438h.875zm0 3.063h-.875v.438h.875zm1.313-1.75h-.438v.875h.438z" fill="#3f581a"/>
`;function Ms(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Jo}
	</svg>`}var Xo=j`
	<path d="M4.813 4.375h.438v-.437h1.313V3.5H5.251v-.437h-.438V1.75h.875v-.437H4.375v.438H3.063v-.438h-.438V.875H1.75v.438h-.437v.438H.875v.438H.438v2.625h.438v.438h.438v.438h.438v-.875h1.75v.438h-.439v.438h.438v.438h.875v-.438h1.313v-.438h-.875z" fill="#54cfff"/>
	<path d="M3.938 4.813H3.5v.438h.438zm1.75.438H5.25v.438h.438zm.875-1.75h-.438v.438h.438zM5.25 3.063h-.438v.438h.438zM1.312 4.376H.875v.438h.438zm.438.438h-.437v.875h.438zm2.625.875H3.063v.438h1.313zm0-1.313h-.437v.438h.438z" fill="#4282D8"/>
	<path d="M3.938 0H3.5v.438h.438zm.438.438h-.438v.438h.438zm-.876 0H1.75v.438H3.5zM1.75.875h-.437v.438h.438zm1.313 0h-.438v.438h.438zm.438.438h-.438v.438h.438zm.875 0h-.438v.438h.438zM5.689.875H4.376v.438h1.313zm.438.438h-.438v.438h.438zm-4.814 0H.875v.438h.438zm-.438.437H.438v.438h.438zm-.437.438H0v2.625h.438zm.875.438H.875v1.75h.438zm.438-.438h-.438v.438h.438zm2.188-.438H1.75v.438h2.188z" fill="#000"/>
	<path d="M3.938 1.75H3.5v.875h.438zm1.75 0h-.875v.438h.875z" fill="#000"/>
	<path d="M5.25 1.75h-.438v1.313h.438zm1.313 1.313H5.25v.438h1.313zm.438.438h-.438v.438h.438zm-2.625-.875h-.438v1.75h.438zm2.188 1.313H5.251v.438h1.313zm-1.313.438h-.438v.875h.438z" fill="#000"/>
	<path d="M5.688 4.813h-.875v.438h.875zm.438.438h-.438v.438h.438zm-.438.438H4.375v.438h1.313zm-1.313.438h-1.75v.438h1.75zM3.5 4.814H1.75v.438H3.5zm-.875 1.75h-.437v.438h.438zm-.438-.438H1.75v.438h.438zm-.438-.438h-.436v.438h.438zm.438-.438H1.75v.438h.438zm.875 0h-.437v.438h.438zm-1.75 0H.875v.438h.438zm-.438-.438H.438v.438h.438zm.875-.438h-.436v.438h.438zm2.188 0H3.5v.438h.438z" fill="#000"/>
	<path d="M3.938 2.625H3.5v-.437H1.75v.438h-.437v1.75h.438v.438h1.75v-.438h.438z" fill="#9af4dc"/>
	<path d="M3.5 4.375H1.75v.438H3.5zm-1.75-.437h-.437v.438h.438zm2.188 0H3.5v.438h.438z" fill="#6c9ca6"/>
	<path d="M1.75 2.625h-.437v.438h.438zm.875.438h-.437v.438h.438zm.875-.875H1.75v.438H3.5z" fill="#f0f0f0"/>
	<path d="M3.5 5.688h-.437v.438h.438z" fill="#000"/>
	<path d="M.875 2.188H.438v.875h.438zm.875-.875h-.437v.438h.438zm.875-.438H1.75v.438h.875zm3.063.438H4.375v.438h1.313zM3.938.438H3.5v.438h-.437v.438h.438v.438h.438v-.439h.438V.875h-.439zM2.625 5.25h-.437v.438H1.75v.438h.438v.438h.438v-.438h.438v-.438h-.439z" fill="#f0f0f0"/>
`;function Ts(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Xo}
	</svg>`}var Ko=j`
	<path d="M5.688 1.313V.875h-.875v.438h-.438V.875h-.437V.438h-.875v.438h-.438v.438h-.437V.875h-.875v.438H.875v1.75h.875v.438h.438v-.438h2.625v.438h.438v-.438h.875v-1.75z" fill="#d1cdd5"/>
	<path d="M6.125 3.938V3.5h-1.75v-.437h-1.75v.438H.875v.438H.438v1.313h.438v.438h1.75v.438h.438v.438h.875v-.438h.438V5.69h1.75v-.438h.438V3.938z" fill="#57595f"/>
	<path d="M3.938 0h-.875v.438h.875zm-.875.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438zm-1.313 0h-.438v.438h.438zM2.625.875h-.437v.438h.438zM2.188.438h-.875v.438h.875zm-1.313.875H.438v1.75h.438zm.438-.438H.875v.438h.438zM.875 3.5H.438v.438h.438zm-.437.438H0v1.313h.438zm.438 1.313H.438v.438h.438zm1.75.438H.875v.438h1.75zm.438.438h-.439v.438h.438zm.875.438h-.876v.438h.875zm.438-.438h-.439v.438h.438zm1.75-.438h-1.75v.438h1.75zm.438-.438h-.438v.438h.438zm.438-1.313h-.438v1.313h.438zM6.565 3.5h-.438v.438h.438zm0-2.188h-.438v1.75h.438zM2.188 3.5H1.75v.438h.438zm.438-.438h-.438V3.5h.438zm1.75-.438H2.625v.438h1.75zm.438.438h-.438V3.5h.438zm.438.438h-.438v.438h.438zm.438-.438h-.438V3.5h.875v-.437zm-4.377.001H.875v.438h.875v-.438z" fill="#000"/>
	<path d="M.875 4.813H.438v.438h.438zm.438.438H.875v.438h.438zm1.75.438h-.438v.438h.438zm1.313 0h-.438v.438h.438zm-.438.438h-.875v.438h.875zm2.188-.875h-.438v.438h.438zm.438-1.313h-.438v1.313h.438z" fill="#35363a"/>
	<path d="M1.313 2.625H.875v.438h.438zm.875.438H1.75v.438h.438zm3.063 0h-.438v.438h.438zm-2.626-.438h-.437v.438h.438zm2.188 0h-.438v.438h.438z" fill="#847d8b"/>
	<path d="M5.25 3.063h-.438v.438h.438zm-.875-.875h-1.75v.438h1.75zm1.75-.438h-.438v1.313h.438z" fill="#847d8b"/>
	<path d="M1.75 1.75h-.437v.438h.438zm-.437-.437H.875v.438h.438zm.875-.438h-.875v.438h.875zm.875 0h-.438v.438h.438zm.875-.438h-.875v.438h.875zm.438.438h-.438v.438h.438zm1.313 0h-.875v.438h.875zm.438.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M.875 3.938H.438v.438h.438zm.438-.438H.875v.438h.438zm1.313 0h-.438v.438h.438zm1.75-.438H2.625V3.5h1.75zm.875.875h-.438v.438h.438zm.875-.438h-.875v.438h.875z" fill="#d8d8d8"/>
`;function Cs(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Ko}
	</svg>`}var el=j`
	<path d="M6.125 1.75v-.437h-.438V.875h-.438V.438H2.625v.438H1.75v.438h-.437v.438H.875v.875H.438v2.188h.438v.438h.438v.438h.438v.438h.438v.438h2.188v-.438h.875v-.438h.438v-.438h.438v-.875h.438V1.75z" fill="#bcef42"/>
	<path d="M6.563.438h-.875v.438h.875z" fill="#f0f0f0"/>
	<path d="M1.313 5.688H.438v.438h.875z" fill="#bcef42"/>
	<path d="M1.75 6.125H.438v.438h1.313z" fill="#7fb134"/>
	<path d="M6.563 3.5h-.438v.875h.438z" fill="#816bee"/>
	<path d="M5.25.438H2.625v.438H5.25z" fill="#f0f0f0"/>
	<path d="M5.25.875H2.625v.438H5.25z" fill="#b79cf8"/>
	<path d="M4.375 6.125H2.188v.438h2.188z" fill="#816bee"/>
	<path d="M6.563.875h-.438v.438h.438z" fill="#bcef42"/>
	<path d="M2.625 2.188h-.437v.438h.438zM1.313 1.75H.875v.438h.438zm.438-.438h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.625 1.313h-.437v.438h.438zm3.063 0H5.25v.438h.438z" fill="#b79cf8"/>
	<path d="M2.188.875H1.75v.438h.438zm.875 1.75h-.438v.438h.438zM.875 5.25H.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M6.125 4.813h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438z" fill="#816bee"/>
	<path d="M6.563.438v.875h-.438V.875h-.438v.438h.438v.438h.438v2.625h.438V.438zm-5.25.875H.875v.438h.438zm.438-.438h.875V.438H1.75zh-.438v.438h.438zm4.813 3.5h-.438v.875h.438zM.875 1.75H.438v.875h.438zM5.25 6.125h-.875v.438h.875zm.875-.875h-.438v.438h.438zm-4.812 0H.875v.438h.438zm.438.438h-.438v.438h.438zm-.875-.875H.438v.438h.438zm4.813.875h-.438v.438h.438zM.438 2.625H0v3.938h.438z" fill="#000"/>
	<path d="M5.25.875h.438V.438h.875V0H2.625v.438H5.25zM2.188 6.563v-.438H1.75v.438H.438v.438h3.938v-.438z" fill="#000"/>
	<path d="M.875 2.625H.438V3.5h.438z" fill="#f0f0f0"/>
	<path d="M4.375 2.625H3.5v.438h.875zm-.438 1.75h-.874v.438h.875zm.875-1.313h-.438v.875h.438zm-3.5 1.75h.875v-.438H1.75V2.188h-.437zm3.5-3.063H3.063v.438h1.75zm-.438 3.5H2.625v.438h1.75zm2.188-3.063h-.438v1.313h.438zM.875 3.5H.438v1.313h.438zm1.313-1.75H1.75v.438h.438zm1.313 1.313h-.438v.438h.438zm-.438.875h-.438v.438h.438zm-.438.875h-.437v.438h.438zm1.75-.875h-.437v.438h.438zm.438.875h-.438v.438h.438zm.438-.438h-.438v.438h.438zm-2.188-1.75v-.437h-.438v.438h-.437v1.313h.438V2.625zm3.063-.875h-.438v.438h.438zm-.875.438h-.438v.438h.438zm.438.438h-.438v1.75h.438zM1.313 4.813H.875v.438h.438zm.438.438h-.438v.438h.438zm.438.438H1.75v.438h.438z" fill="#b79cf8"/>
`;function Es(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${el}
	</svg>`}var tl=j`
	<path d="M6.125 1.75v-.437h-.438V.875h-.438V.438H1.75v.438h-.437v.438H.875v.438H.438v2.625h.438v.438h.438v.438h.438v.875h.438v.438h2.625v-.438h.438v-.875h.438v-.438h.438v-.438h.438V1.75z" fill="#d1cdd5"/>
	<path d="M1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438zm-.438.438H.438v.438h.438zm.875 3.938h-.437v.875h.438zm-.438-.438H.875v.438h.438zm.875 1.313H1.75v.438h.438zM.874 4.376H.438v.438h.438z" fill="#000"/>
	<path d="M1.75 4.813h-.437v.438h.438zm.438.875H1.75v.438h.438zm-.875-1.313H.875v.438h.438zm1.75-1.313H1.75v1.313h1.313z" fill="#847d8b"/>
	<path d="M3.063 3.5h-.875v.875h.875z" fill="#57595f"/>
	<path d="M5.25 3.063H3.938v1.313h1.313z" fill="#847d8b"/>
	<path d="M5.25 3.5h-.875v.875h.875z" fill="#57595f"/>
	<path d="M5.25 5.254h.438v-.438H5.25zm-.438.875h.438v-.438h-.438zm.875-1.313h.438v-.438h-.438z" fill="#847d8b"/>
	<path d="M.438 1.75H0v2.625h.438z" fill="#000"/>
	<path d="M.875 1.75H.438v2.625h.438z" fill="#fff"/>
	<path d="M5.25.879h.438V.441H5.25zm.438.438h.438V.879h-.438zm.438.438h.438v-.438h-.438zM5.251 6.13h.438v-.875h-.438zm.438-.875h.438v-.438h-.438zm-.875 1.313h.438V6.13h-.438zm1.313-1.75h.438V4.38h-.438zm.438-.438h.438V1.755h-.438z" fill="#000"/>
	<path d="M6.125 4.379h.438V1.754h-.438z" fill="#847d8b"/>
	<path d="M1.75 0v.438h3.5V0z" fill="#000"/>
	<path d="M1.75.875h-.437v.438h.438zm-.437.438H.875v.438h.438zm.438.438h-.438v.438h.438zm3.5-.433h.438V.88h-.438zm.438.438h.438v-.438h-.438zM1.75.438v.438h3.5V.438z" fill="#fff"/>
	<path d="M2.188 6.563v.438h2.625v-.438z" fill="#000"/>
	<path d="M2.188 6.125v.438h2.625v-.438z" fill="#847d8b"/>
	<path d="M3.063 5.688h-.438v.875h.438zm1.313 0h-.438v.875h.438z" fill="#57595f"/>
`;function $s(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${tl}
	</svg>`}var il=j`
	<path d="M3.063 0H1.75v.438h1.313zm1.75.438h-1.75v.438h1.75zm-.875 2.187H3.5v1.75h.438zm-3.5-.437H0v2.625h.438zM6.563.875h-1.75v.438h1.75z" fill="#000"/>
	<path d="M3.063.438H1.75v.438h1.313zm1.75.438h-1.75v.438h1.75zm1.75.438h-1.75v.438h1.75z" fill="#f0f0f0"/>
	<path d="M3.063 6.563H1.75v.438h1.313z" fill="#000"/>
	<path d="M2.625 6.125v-.438h-.437v-.875H1.75V2.188h.438v-.875h.438V.875H1.75v.438H.875v1.75H.438v1.75h.438v.875h.438v.438h.438v.438h1.313v-.438z" fill="#ffe361"/>
	<path d="M3.063 6.125H1.75v.438h1.313z" fill="#ffb84b"/>
	<path d="M4.813 6.125h-1.75v.438h1.75z" fill="#000"/>
	<path d="M4.375 5.688V5.25h-.437v-.875H3.5v-1.75h.438V1.75h.438v-.437H3.063v.438h-.438v1.313h-.437v1.75h.438v.875h.438v.438h1.75v-.438z" fill="#ffe361"/>
	<path d="M6.563 5.688h-1.75v.438h1.75zM1.75.438h-.437v.438h.438zm-.437.437H.875v.438h.438zm-.438.438H.438v.875h.438zm6.125 0h-.438v.438H7zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.875h.438zm.875 3.063h-.438v.438h.438zm-.438-.438h-.438v.438h.438zm-.438-.875h-.438v.875h.438zm-.438-.875h-.438v.875h.438zM1.747 6.127h-.434v.438h.438zm-.438-.438H.875v.438h.438zm-.438-.875H.438v.875h.438zm1.313-2.625H1.75v2.625h.438zM3.059.876h-.434v.438h.438zm-.434.437h-.437v.875h.438z" fill="#000"/>
	<path d="M.875 2.188H.438v.875h.438zm1.75 0h-.437v.875h.438z" fill="#f0f0f0"/>
	<path d="M2.188 1.313H1.75v.875h.438z" fill="#ffb84b"/>
	<path d="M4.813 1.313h-.438v.438h.438z" fill="#000"/>
	<path d="M1.75.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M2.625.875h-.437v.438h.438zm1.313.875H3.5v.875h.438zm.438-.438h-.438v.438h.438zm-2.188 3.5H1.75v.438h.438zm-.438.875h-.437v.438h.438zm-.438-.875H.875v.875h.438zm2.188.875v-.438h-.437v-.438h-.438v.875h.438v.438h1.75v-.438zm.438-1.313H3.5v.438h.438z" fill="#ffb84b"/>
	<path d="M4.375 5.688V5.25h-.437v-.875H3.5v-1.75h.438V1.75h.438v-.437H3.063v.438h-.438v1.313h-.437v1.75h.438v.875h.438v.438h1.75v-.438z" fill="url(#a)"/>
	<path d="M6.125 5.25v-.438h-.438v-.874h-.438v-.875h.438v-.875h.438V1.75H4.812v.438h-.438v.438h-.436v1.75h.438v.875h.438v.438h1.75v-.438z" fill="#ff2c52"/>
	<path d="M5.688 2.188H5.25v.875h.438zm.438-.438h-.438v.438h.438zm-.438 2.188H5.25v.438h.438zM5.25 5.251v-.438h-.875v.438h.438v.438h1.75v-.438z" fill="#be0351"/>
	<path d="M1.313 1.313H.875v.438h.438zm0 1.75H.875v.438h.438zm1.75-1.75h-.438v.438h.438zm1.75.438h-.438v.438h.438zm-.438.875h-.437v.438h.438z" fill="#f0f0f0"/>
	<path d="M4.375 1.75h-.437v.875h.438zM3.062 5.688h-.437v.438h.438zm-.438-.875h-.436v.875h.438zm2.188.438h-.438v.438h.438zm-.438-.875h-.436v.875h.438z" fill="#000"/>
	<defs>
		<radialGradient id="a" cx=".75" cy=".5" r="1" fx=".75" fy=".5">
		<stop stop-color="#ff2c52" offset="30%"/>
		<stop stop-color="#ffe361" offset="70%"/>
		</radialGradient>
	</defs>
`;function Ds(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${il}
	</svg>`}var sl=j`
	<path d="M4.813.438v.438h-.438v.438h-.437v.438H3.5v.438h-.437v.875h-.438v.438H3.5v.875h.438v-.44h.875V3.5h.438v-.437h.438v-.438h.438v-.437h.438V.438z" fill="#d1cdd5"/>
	<path d="M1.313 3.938h.438v.438h.875v.875h.438v.438h.875v.438h.875v-.875h-.876v-.438H3.5v-.438h-.437v-.438h-.438V3.5h-.437v-.437H1.75v-.875H.875v.875h.438z" fill="#ffe361"/>
	<path d="M2.188 4.813h-.875v.875h.875zm-.875.875H.438v.875h.875z" fill="#ffe361"/>
	<path d="M4.813.438h-.438v.438h.438zm-.438.438h-.437v.438h.438zm-.437.437H3.5v.438h.438zM3.5 1.75h-.437v.438h.438zm-.437.438h-.438v.875h.438zm-.875 0H1.75v.875h.438zm-1.313 0H.438v.875h.438zm.438.875H.875v.875h.438zm3.5.875h-.875v.438h.875zm0 .875h-.875v.438h.875zm.438.438h-.438v.875h.438z" fill="#000"/>
	<path d="M6.563.438h-.438v1.75h.438z" fill="#847d8b"/>
	<path d="M.438 5.688H0v.875h.438zm4.375.438h-.875v.438h.875zm-.875-.438h-.875v.438h.875z" fill="#000"/>
	<path d="M2.188 5.25h-.875v.438h.875zm-.875.875H.438v.438h.875z" fill="#ffb84b"/>
	<path d="M1.313 6.125v.438h.438v-.438h.438v-.438h-.876zm1.313-.875v-.875H1.75v-.437h-.437v.875h.875v.875h.875V5.25zm-1.313 0v-.438H.875v.438H.438v.438h.875zm0 1.313H.438v.438h.875zM1.75 1.75H.875v.438h.875zm1.313 2.188v.438h.438V3.5h-.876v.438z" fill="#000"/>
	<path d="M5.688 1.313H5.25v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.436v.438h.438zm-.436.436H3.5v.438h.438z" fill="#847d8b"/>
	<path d="M3.063 3.063h-.438v.438h.438z" fill="#f0f0f0"/>
	<path d="M1.75 3.5h-.437v.438h.438zm-.437-.875H.875v.438h.438zm.875 1.313H1.75v.438h.438zm.875.875h-.438v.438h.438zm.438.438h-.438v.438h.438zm.875.438h-.438v.438h.438z" fill="#ffb84b"/>
	<path d="M3.938 4.375H3.5v.438h.438zM2.625 3.063h-.437v.438h.438zm3.938-.875h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438-3.5V.44h1.75v1.75h.438V0z" fill="#000"/>
	<path d="M4.813 5.25h-.438v.438h.438zm-.875-.438H3.5v.438h.438zM3.5 4.374h-.437v.438h.438zm-.437-.436h-.438v.438h.438zM2.625 3.5h-.437v.438h.438zm-.437-.437H1.75v.438h.438zM3.5 2.188h-.437v.438h1.313v-.438h-.438V1.75H3.5zM4.375.875v.438h-.437v.438h1.313v-.438h-.438V.875zm1.75-.438H4.812v.438h1.313z" fill="#f0f0f0"/>
	<path d="M6.125 2.188h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.438.438h-.438v.438h.438zm-.873.436H3.5v.438h.438z" fill="#847d8b"/>
	<path d="M1.75 2.188h-.437v.438h.438zm0 2.625h-.437v.438h.438zm-.875.875H.438v.438h.438z" fill="#f0f0f0"/>
`;function js(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${sl}
	</svg>`}var al=j`
	<path d="M5.688 2.625v-.437H5.25V1.75h-.438v-.437h-.438V.875h-.436V.438h-.875v.438h-.438v.438h-.437v.438H1.75v.438h-.437v.438H.875v.875H.438v2.188h.438v.438h.875v.438h3.5v-.438h.875v-.438h.438V3.5h-.438v-.875z" fill="#0abbff"/>
	<path d="M3.063 0v.438h.875V0zm-.438.438v.438h.438V.438zm1.313 0v.438h.438V.438zm.438.438v.438h.438V.875zm.438.438v.438h.438v-.439zm.438.438v.438h.438v-.44zm.438.438v.438h.438v-.44zm.438.438v.875h.438v-.878zm-5.69-.003V3.5h.438v-.875zM0 3.5v2.188h.438V3.5zm6.563 0v2.188h.438V3.5zM2.188.875v.438h.438V.875zm-.438.438v.438h.438v-.438zm-.437.437v.438h.438V1.75zm-.438.438v.438h.438v-.438zm-.438 3.5v.438h.438v-.438zm5.688 0v.438h.438v-.438zm-4.375.875v.438h3.5v-.438z" fill="#000"/>
	<path d="M1.75 6.125v.438h3.5v-.438z" fill="#4282d8"/>
	<path d="M.875 6.125v.438h.875v-.438zm5.25.438v-.438H5.25v.438z" fill="#000"/>
	<path d="M3.063.438v.438h.875V.438z" fill="#fff"/>
	<path opacity=".5" d="M4.813 3.5v-.437h-.438v-.438h-.437v-.437h-.875v.438h-.438v.438h-.437v.438H1.75v1.313h.438v.438h2.625v-.438h.438V3.5z" fill="#fff"/>
	<path d="M2.625.875v.438h.438V.875zm-.437.438v.438h.438v-.438zm.438.438v.438h.438V1.75zM1.75 1.75v.438h.438V1.75zm-.437.438v.438h.438v-.438zm-.438.437V3.5h.438v-.875zM.438 3.5v.875h.438V3.5z" fill="#fff"/>
	<path d="M5.25 2.188v.438h.438v-.438zm.438.438v.875h.438v-.876zm.438.875v1.75h-.438v.438H5.25v.438h.875v-.438h.438V3.5zM.875 6.125h.875v-.438H.875z" fill="#4282d8"/>
`;function Ss(t={}){return g`<svg
		${S(t)}
		aria-hidden="true"
		role="img"
		width="14"
		height="14"
		viewBox="0 0 7 7"
		fill="none"
		xmlns="http://www.w3.org/2000/svg"
	>
		${al}
	</svg>`}var rl=globalThis.$discordMessage??{};function Yt(){return rl}var Di={blue:"https://cdn.discordapp.com/embed/avatars/0.png",gray:"https://cdn.discordapp.com/embed/avatars/1.png",green:"https://cdn.discordapp.com/embed/avatars/2.png",orange:"https://cdn.discordapp.com/embed/avatars/3.png",red:"https://cdn.discordapp.com/embed/avatars/4.png",pink:"https://cdn.discordapp.com/embed/avatars/5.png"},ha=Yt().avatars??{},He=Object.assign(Di,ha,{default:Di[ha.default]??ha.default??Di.blue}),it=Yt().profiles??{},Vr=Yt().defaultTheme==="light"?"light":"dark",Lr=Yt().defaultMode==="compact"?"compact":"cozy",Ir=Yt().defaultBackground==="none"?"none":"discord",Or=new Map([["heart",vs()],["crystal",ms()],["diamond",ps()],["explosion",fs()],["flame",us()],["flower",gs()],["key",_s()],["leaf",bs()],["lightning",ys()],["magic",xs()],["moon",zs()],["mushroom",ws()],["mythical",ks()],["ornament",Ms()],["plasma",Ts()],["rock",Cs()],["shell",Es()],["skull",$s()],["sun",Ds()],["sword",js()],["water",Ss()]]);var ol=j`
	<path
		fill="currentColor"
		d="M18.91 12.98a5.45 5.45 0 0 1 2.18 6.2c-.1.33-.09.68.1.96l.83 1.32a1 1 0 0 1-.84 1.54h-5.5A5.6 5.6 0 0 1 10 17.5a5.6 5.6 0 0 1 5.68-5.5c1.2 0 2.32.36 3.23.98Z"
	/>
	<path
		fill="currentColor"
		d="M19.24 10.86c.32.16.72-.02.74-.38L20 10c0-4.42-4.03-8-9-8s-9 3.58-9 8c0 1.5.47 2.91 1.28 4.11.14.21.12.49-.06.67l-1.51 1.51A1 1 0 0 0 2.4 18h5.1a.5.5 0 0 0 .49-.5c0-4.2 3.5-7.5 7.68-7.5 1.28 0 2.5.3 3.56.86Z"
	/>
`;function ji(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 20 20"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ol}
	</svg>`}var ll=j`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M10.99 3.16A1 1 0 1 0 9 2.84L8.15 8H4a1 1 0 0 0 0 2h3.82l-.67 4H3a1 1 0 1 0 0 2h3.82l-.8 4.84a1 1 0 0 0 1.97.32L8.85 16h4.97l-.8 4.84a1 1 0 0 0 1.97.32l.86-5.16H20a1 1 0 1 0 0-2h-3.82l.67-4H21a1 1 0 1 0 0-2h-3.82l.8-4.84a1 1 0 1 0-1.97-.32L15.15 8h-4.97l.8-4.84ZM14.15 14l.67-4H9.85l-.67 4h4.97Z"
	/>
`;function Si(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${ll}
	</svg>`}var nl=j`
	<path
		fill="currentColor"
		d="M12 2.81a1 1 0 0 1 0-1.41l.36-.36a1 1 0 0 1 1.41 0l9.2 9.2a1 1 0 0 1 0 1.4l-.7.7a1 1 0 0 1-1.3.13l-9.54-6.72a1 1 0 0 1-.08-1.58l1-1L12 2.8ZM12 21.2a1 1 0 0 1 0 1.41l-.35.35a1 1 0 0 1-1.41 0l-9.2-9.19a1 1 0 0 1 0-1.41l.7-.7a1 1 0 0 1 1.3-.12l9.54 6.72a1 1 0 0 1 .07 1.58l-1 1 .35.36ZM15.66 16.8a1 1 0 0 1-1.38.28l-8.49-5.66A1 1 0 1 1 6.9 9.76l8.49 5.65a1 1 0 0 1 .27 1.39ZM17.1 14.25a1 1 0 1 0 1.11-1.66L9.73 6.93a1 1 0 0 0-1.11 1.66l8.49 5.66Z"
	/>
`;function Hi(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${nl}
	</svg>`}var cl=j`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M6 9h1V6a5 5 0 0 1 10 0v3h1a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3v-8a3 3 0 0 1 3-3Zm9-3v3H9V6a3 3 0 1 1 6 0Zm-1 8a2 2 0 0 1-1 1.73V18a1 1 0 1 1-2 0v-2.27A2 2 0 1 1 14 14Z"
	/>
`;function Vi(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${cl}
	</svg>`}var hl=j`
	<path
		fill="currentColor"
		d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM15.1 20.75c-.58.14-1.1-.33-1.1-.92v-.03c0-.5.37-.92.85-1.05a7 7 0 0 0 0-13.5A1.11 1.11 0 0 1 14 4.2v-.03c0-.6.52-1.06 1.1-.92a9 9 0 0 1 0 17.5Z"
	/>
	<path
		fill="currentColor"
		d="M15.16 16.51c-.57.28-1.16-.2-1.16-.83v-.14c0-.43.28-.8.63-1.02a3 3 0 0 0 0-5.04c-.35-.23-.63-.6-.63-1.02v-.14c0-.63.59-1.1 1.16-.83a5 5 0 0 1 0 9.02Z"
	/>
`;function Li(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-hidden="false"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${hl}
	</svg>`}var li=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},st=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ce=pt("light-theme"),Pe=pt("compact-mode"),da=pt("no-background"),dl=(()=>{let t=[Z("discord-messages")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[ft({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],v=[ft({context:da}),b({type:Boolean,reflect:!0,attribute:"no-background"})],r=[ft({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],p=[b({reflect:!0,attribute:"channel-type"})],d=[b({reflect:!0,attribute:"channel-name"})],li(this,null,u,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,L)=>{y.lightTheme=L}},metadata:x},n,h),li(this,null,v,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(y)=>("noBackground"in y),get:(y)=>y.noBackground,set:(y,L)=>{y.noBackground=L}},metadata:x},m,o),li(this,null,r,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(y)=>("compactMode"in y),get:(y)=>y.compactMode,set:(y,L)=>{y.compactMode=L}},metadata:x},_,f),li(this,null,p,{kind:"accessor",name:"channelType",static:!1,private:!1,access:{has:(y)=>("channelType"in y),get:(y)=>y.channelType,set:(y,L)=>{y.channelType=L}},metadata:x},c,l),li(this,null,d,{kind:"accessor",name:"channelName",static:!1,private:!1,access:{has:(y)=>("channelName"in y),get:(y)=>y.channelName,set:(y,L)=>{y.channelName=L}},metadata:x},D,H),li(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		:host {
			color: #fff;
			background-color: #36393e;
			display: block;
			font-size: 16px;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			line-height: 170%;
			border: 1px solid rgba(255, 255, 255, 0.05);
		}

		:host([light-theme]) {
			color: #747f8d;
			background-color: #fff;
			border-color: #dedede;
		}

		:host([no-background]) {
			background-color: unset;
		}

		::slotted(*) {
			padding-top: 0.125rem;
			padding-bottom: 0.125rem;
		}

		::slotted(*:first-child) {
			margin-top: 0.5rem;
		}

		::slotted(*:not(:first-child)) {
			margin-top: 1.0625rem;
		}

		:host([compact-mode]) ::slotted(*:not(:first-child)) {
			margin-top: unset;
		}

		::slotted(*:last-child) {
			margin-bottom: 0.5rem;
			border-bottom-width: 0;
		}

		:host .discord-channel-header {
			display: flex;
			align-items: center;
			padding: 0.5rem 1rem;
			box-shadow:
				0 2px 0 0 rgba(0, 0, 0, 0.05),
				0 1.5px 0 0 rgba(0, 0, 0, 0.05),
				0 1px 0 0 rgba(0, 0, 0, 0.16);
		}

		:host .discord-channel-icon {
			height: 24px;
			width: auto;
			margin: 0 8px;
			position: relative;
			flex: 0 0 auto;
			color: #80848e;
		}

		:host([light-theme]) .discord-channel-icon {
			color: #6d6f78;
		}

		:host .discord-channel-name {
			margin: 0 8px 0 0;
			flex: 0 0 auto;
			min-width: auto;
		}
	`;#e=st(this,n,!1);get lightTheme(){return this.#e}set lightTheme(x){this.#e=x}#t=(st(this,h),st(this,m,!1));get noBackground(){return this.#t}set noBackground(x){this.#t=x}#i=(st(this,o),st(this,_,!1));get compactMode(){return this.#i}set compactMode(x){this.#i=x}#s=(st(this,f),st(this,c,void 0));get channelType(){return this.#s}set channelType(x){this.#s=x}#a=(st(this,l),st(this,D,void 0));get channelName(){return this.#a}set channelName(x){this.#a=x}connectedCallback(){if(super.connectedCallback(),this.lightTheme||Vr==="light"&&this.lightTheme)this.lightTheme=!0;if(this.compactMode||Lr==="compact"&&this.compactMode)this.compactMode=!0;if(this.noBackground||Ir==="none"&&this.noBackground)this.noBackground=!0}render(){let x;switch(this.channelType){case"text":x=g`${Si()}`;break;case"voice":x=g`${Li()}`;break;case"locked":x=g`${Vi()}`;break;case"thread":x=g`${Hi()}`;break;case"forum":x=g`${ji()}`;break}return g`
			${P(this.channelType&&this.channelName,()=>g`<div class="discord-channel-header">
						<div class="discord-channel-icon">${x}</div>
						<div class="discord-channel-name">${this.channelName}</div>
					</div>`)}
			<slot></slot>
		`}constructor(){super(...arguments);st(this,H)}static{st(e,s)}};return J=e})();var ni=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},at=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ml=(()=>{let t=[Z("discord-link")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],v=[b()],r=[b()],p=[b()],d=[b()],ni(this,null,u,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,L)=>{y.lightTheme=L}},metadata:x},n,h),ni(this,null,v,{kind:"accessor",name:"href",static:!1,private:!1,access:{has:(y)=>("href"in y),get:(y)=>y.href,set:(y,L)=>{y.href=L}},metadata:x},m,o),ni(this,null,r,{kind:"accessor",name:"rel",static:!1,private:!1,access:{has:(y)=>("rel"in y),get:(y)=>y.rel,set:(y,L)=>{y.rel=L}},metadata:x},_,f),ni(this,null,p,{kind:"accessor",name:"target",static:!1,private:!1,access:{has:(y)=>("target"in y),get:(y)=>y.target,set:(y,L)=>{y.target=L}},metadata:x},c,l),ni(this,null,d,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(y)=>("type"in y),get:(y)=>y.type,set:(y,L)=>{y.type=L}},metadata:x},D,H),ni(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		a {
			color: #00aff4;
			text-decoration: none;
		}

		a:hover {
			text-decoration: underline;
		}

		.discord-link-light-theme a {
			color: #00b0f4;
		}
	`;#e=at(this,n,!1);get lightTheme(){return this.#e}set lightTheme(x){this.#e=x}#t=(at(this,h),at(this,m,void 0));get href(){return this.#t}set href(x){this.#t=x}#i=(at(this,o),at(this,_,void 0));get rel(){return this.#i}set rel(x){this.#i=x}#s=(at(this,f),at(this,c,void 0));get target(){return this.#s}set target(x){this.#s=x}#a=(at(this,l),at(this,D,void 0));get type(){return this.#a}set type(x){this.#a=x}render(){return g`<a
			href=${Q(this.href)}
			rel=${Q(this.rel)}
			target=${Q(this.target)}
			type=${Q(this.type)}
			class=${ue({"discord-link-light-theme":this.lightTheme})}
			><slot></slot
		></a>`}constructor(){super(...arguments);at(this,H)}static{at(e,s)}};return J=e})();var pl=j`
	<path
		fill="currentColor"
		d="M12 2a1 1 0 0 1 1 1v10.59l3.3-3.3a1 1 0 1 1 1.4 1.42l-5 5a1 1 0 0 1-1.4 0l-5-5a1 1 0 1 1 1.4-1.42l3.3 3.3V3a1 1 0 0 1 1-1ZM3 20a1 1 0 1 0 0 2h18a1 1 0 1 0 0-2H3Z"
	/>
`;function Qt(t={}){return g`<svg
		${S(t)}
		class="discord-icon-download"
		aria-hidden="true"
		role="img"
		xmlns="http://www.w3.org/2000/svg"
		width="20"
		height="20"
		fill="none"
		viewBox="0 0 24 24"
	>
		${pl}
	</svg>`}var fl=j`
	<path fill="currentColor" d="M6 4a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1H6ZM15 4a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1h-3Z"></path>
`;function Ii(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="16" height="16" fill="none" viewBox="0 0 24 24">${fl}</svg>`}var ul=j`
	<path fill="currentColor" d="M9.25 3.35C7.87 2.45 6 3.38 6 4.96v14.08c0 1.58 1.87 2.5 3.25 1.61l10.85-7.04a1.9 1.9 0 0 0 0-3.22L9.25 3.35Z"></path>
`;function Oi(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="16" height="16" fill="none" viewBox="0 0 24 24">${ul}</svg>`}var gl=j`
	<path fill="currentColor" d="M12,5 L12,1 L7,6 L12,11 L12,7 C15.31,7 18,9.69 18,13 C18,16.31 15.31,19 12,19 C8.69,19 6,16.31 6,13 L4,13 C4,17.42 7.58,21 12,21 C16.42,21 20,17.42 20,13 C20,8.58 16.42,5 12,5 L12,5 Z"></path>
`;function Pi(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="16" height="16" fill="none" viewBox="0 0 24 24">${gl}</svg>`}var vl=j`
	<path fill="currentColor" d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM15.1 20.75c-.58.14-1.1-.33-1.1-.92v-.03c0-.5.37-.92.85-1.05a7 7 0 0 0 0-13.5A1.11 1.11 0 0 1 14 4.2v-.03c0-.6.52-1.06 1.1-.92a9 9 0 0 1 0 17.5Z"></path>
	<path fill="currentColor" d="M15.16 16.51c-.57.28-1.16-.2-1.16-.83v-.14c0-.43.28-.8.63-1.02a3 3 0 0 0 0-5.04c-.35-.23-.63-.6-.63-1.02v-.14c0-.63.59-1.1 1.16-.83a5 5 0 0 1 0 9.02Z"></path>
`;function Ni(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">${vl}</svg>`}var _l=j`
	<path fill="currentColor" d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM15.18 15.36c-.55.35-1.18-.12-1.18-.78v-.27c0-.36.2-.67.45-.93a2 2 0 0 0 0-2.76c-.24-.26-.45-.57-.45-.93v-.27c0-.66.63-1.13 1.18-.78a4 4 0 0 1 0 6.72Z"></path>
`;function Ai(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">${_l}</svg>`}var bl=j`
	<path fill="currentColor" d="M12 3a1 1 0 0 0-1-1h-.06a1 1 0 0 0-.74.32L5.92 7H3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1h2.92l4.28 4.68a1 1 0 0 0 .74.32H11a1 1 0 0 0 1-1V3ZM22.7 8.3a1 1 0 0 0-1.4 0L19 10.58l-2.3-2.3a1 1 0 1 0-1.4 1.42L17.58 12l-2.3 2.3a1 1 0 0 0 1.42 1.4L19 13.42l2.3 2.3a1 1 0 0 0 1.4-1.42L20.42 12l2.3-2.3a1 1 0 0 0 0-1.4Z"></path>
`;function Ri(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">${bl}</svg>`}var ci=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},rt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},yl=(()=>{let t=[Z("discord-audio-attachment")],i,s=[],e,a=cs,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b({type:Number})],p=[b({attribute:"bytes-unit"})],d=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],ci(this,null,u,{kind:"accessor",name:"href",static:!1,private:!1,access:{has:(y)=>("href"in y),get:(y)=>y.href,set:(y,L)=>{y.href=L}},metadata:x},n,h),ci(this,null,v,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(y)=>("name"in y),get:(y)=>y.name,set:(y,L)=>{y.name=L}},metadata:x},m,o),ci(this,null,r,{kind:"accessor",name:"bytes",static:!1,private:!1,access:{has:(y)=>("bytes"in y),get:(y)=>y.bytes,set:(y,L)=>{y.bytes=L}},metadata:x},_,f),ci(this,null,p,{kind:"accessor",name:"bytesUnit",static:!1,private:!1,access:{has:(y)=>("bytesUnit"in y),get:(y)=>y.bytesUnit,set:(y,L)=>{y.bytesUnit=L}},metadata:x},c,l),ci(this,null,d,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,L)=>{y.lightTheme=L}},metadata:x},D,H),ci(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=[ds,hs,ns,F`
			:host {
				display: grid;
				height: -moz-fit-content;
				height: fit-content;
				grid-auto-flow: row;
				grid-row-gap: 0.25rem;
				grid-template-columns: repeat(auto-fill, minmax(100%, 1fr));
				text-indent: 0;
				min-height: 0;
				min-width: 0;
				padding-top: 0.125rem;
				padding-bottom: 0.125rem;
				position: relative;

				--seek-before-width: 0%;
				--buffered-width: 0%;
				--volume-slider-opacity: 0;
			}

			.discord-audio-attachment-non-visual-media-item {
				width: -moz-fit-content;
				width: fit-content;
				max-width: 100%;
			}

			.discord-media-attachment-mosaic-item-media {
				width: 100%;
			}

			.discord-audio-attachment-wrapper-audio {
				background-color: #282828;
				border-color: #202020;
				border-radius: 8px;
				border-style: solid;
				border-width: 1px;
				box-sizing: border-box;
				color: hsl(0 calc(1 * 0%) 100% / 1);
				display: flex;
				flex-direction: column;
				flex: auto;
				height: auto;
				justify-content: space-between;
				max-width: 100%;
				overflow: visible;
				padding: 16px;
				position: relative;
				user-select: none;
				width: 432px;
			}

			.discord-audio-attachment-light-theme.discord-audio-attachment-wrapper-audio {
				border-color: #f3f3f3;
				background-color: #f9f9f9;
			}

			.discord-audio-attachment-audio-metadata {
				display: flex;
			}

			.discord-audio-attachment-audio-metadata::before {
				width: 24px;
				height: 40px;
				content: '';
				background-image: url('data:image/svg+xml;base64,PHN2ZyBmaWxsPSJub25lIiBoZWlnaHQ9Ijk2IiB2aWV3Qm94PSIwIDAgNzIgOTYiIHdpZHRoPSI3MiIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIj48cGF0aCBkPSJtNzIgMjkuM3Y2MC4zYzAgMi4yNCAwIDMuMzYtLjQ0IDQuMjItLjM4Ljc0LTEgMS4zNi0xLjc0IDEuNzQtLjg2LjQ0LTEuOTguNDQtNC4yMi40NGgtNTkuMmMtMi4yNCAwLTMuMzYgMC00LjIyLS40NC0uNzQtLjM4LTEuMzYtMS0xLjc0LTEuNzQtLjQ0LS44Ni0uNDQtMS45OC0uNDQtNC4yMnYtODMuMmMwLTIuMjQgMC0zLjM2LjQ0LTQuMjIuMzgtLjc0IDEtMS4zNiAxLjc0LTEuNzQuODYtLjQ0IDEuOTgtLjQ0IDQuMjItLjQ0aDM2LjNjMS45NiAwIDIuOTQgMCAzLjg2LjIyLjUuMTIuOTguMjggMS40NC41djE2Ljg4YzAgMi4yNCAwIDMuMzYuNDQgNC4yMi4zOC43NCAxIDEuMzYgMS43NCAxLjc0Ljg2LjQ0IDEuOTguNDQgNC4yMi40NGgxNi44OGMuMjIuNDYuMzguOTQuNSAxLjQ0LjIyLjkyLjIyIDEuOS4yMiAzLjg2eiIgZmlsbD0iI2QzZDZmZCIvPjxwYXRoIGQ9Im02OC4yNiAyMC4yNmMxLjM4IDEuMzggMi4wNiAyLjA2IDIuNTYgMi44OC4xOC4yOC4zMi41Ni40Ni44NmgtMTYuODhjLTIuMjQgMC0zLjM2IDAtNC4yMi0uNDQtLjc0LS4zOC0xLjM2LTEtMS43NC0xLjc0LS40NC0uODYtLjQ0LTEuOTgtLjQ0LTQuMjJ2LTE2Ljg4MDAyOWMuMy4xNC41OC4yOC44Ni40NTk5OTkuODIuNSAxLjUgMS4xOCAyLjg4IDIuNTZ6IiBmaWxsPSIjOTM5YmY5Ii8+PHBhdGggY2xpcC1ydWxlPSJldmVub2RkIiBkPSJtMzQuNzYgNDIuMTZjLS43NC0uMy0xLjYtLjE0LTIuMTguNDRsLTguNTggOS40aC02Yy0xLjEgMC0yIC45LTIgMnYxMmMwIDEuMS45IDIgMiAyaDZsOC41OCA5LjQyYy41OC41OCAxLjQ0Ljc0IDIuMTguNDQuNzYtLjMyIDEuMjQtMS4wNiAxLjI0LTEuODZ2LTMyYzAtLjgtLjQ4LTEuNTQtMS4yNC0xLjg0em01LjI0IDMuODR2NGM1LjUyIDAgMTAgNC40OCAxMCAxMHMtNC40OCAxMC0xMCAxMHY0YzcuNzIgMCAxNC02LjI4IDE0LTE0cy02LjI4LTE0LTE0LTE0em0wIDhjMy4zIDAgNiAyLjcgNiA2cy0yLjcgNi02IDZ2LTRjMS4xIDAgMi0uOSAyLTJzLS45LTItMi0yeiIgZmlsbD0iIzU4NjVmMiIgZmlsbC1ydWxlPSJldmVub2RkIi8+PC9zdmc+');
				background-size: 100%auto;
				background-repeat: no-repeat;
			}

			.discord-audio-attachment-audio-metadata-content {
				padding: 0 8px;
				flex: 1 1 auto;
				white-space: nowrap;
				overflow: hidden;
			}

			.discord-audio-attachment-audio-metadata-size {
				color: color-mix(in oklab, hsl(214 calc(1 * 8.1%) 61.2% / 1) 100%, black 0%);
				font-size: 12px;
				line-height: 16px;
				font-weight: 500;
				opacity: 0.7;
				white-space: nowrap;
				text-overflow: ellipsis;
				overflow: hidden;
			}

			.discord-audio-attachment-audio-element {
				display: none !important;
				position: absolute;
				width: 0;
				height: 0;
			}
		`];#e=rt(this,n,void 0);get href(){return this.#e}set href(x){this.#e=x}#t=(rt(this,h),rt(this,m,void 0));get name(){return this.#t}set name(x){this.#t=x}#i=(rt(this,o),rt(this,_,void 0));get bytes(){return this.#i}set bytes(x){this.#i=x}#s=(rt(this,f),rt(this,c,void 0));get bytesUnit(){return this.#s}set bytesUnit(x){this.#s=x}#a=(rt(this,l),rt(this,D,!1));get lightTheme(){return this.#a}set lightTheme(x){this.#a=x}render(){let x=this.name?.replaceAll(/\s/g,"_")?.replaceAll(/[^\w-]/g,"");return g`<div class="discord-media-attachment-non-visual-media-item-container">
			<div class="discord-audio-attachment-non-visual-media-item">
				<div class="discord-media-attachment-mosaic-item-media">
					<div
						class=${ue({"discord-audio-attachment-wrapper-audio":!0,"discord-audio-attachment-light-theme":this.lightTheme})}
					>
						<div class="discord-audio-attachment-audio-metadata">
							<div class="discord-audio-attachment-audio-metadata-content">
								<discord-link
									href=${Q(this.href)}
									ref="noreferrer noopener"
									target="_blank"
									role="button"
									aria-label="Download"
								>
									${x}
								</discord-link>
								<div class="discord-audio-attachment-audio-metadata-size">
									${this.bytes}${P(this.bytesUnit,()=>g` ${this.bytesUnit}`,()=>null)}
								</div>
							</div>
						</div>
						<audio
							${We(this.mediaComponentRef)}
							class="discord-audio-attachment-audio-element"
							preload="metadata"
							@progress=${this.displayBufferedAmount}
							@ended=${this.handleEnded}
						>
							<source src=${Q(this.href)} />
						</audio>
						<div class="discord-media-attachment-controls" style="transform: translateY(0%)">
							<div
								class="discord-media-attachment-video-button"
								tabindex="0"
								aria-label="${this.isPlaying?"Pause":"Play"}"
								role="button"
								@click=${this.handleClickPlayPauseIcon}
								@keydown=${this.handleSpaceToPlayPause}
							>
								${P(this.hasEnded,()=>Pi({class:"discord-media-attachment-control-icon"}),()=>P(this.isPlaying,()=>Ii({class:"discord-media-attachment-control-icon"}),()=>Oi({class:"discord-media-attachment-control-icon"})))}
							</div>
							<div class="discord-media-attachment-duration-time-wrapper">
								<span role="status" class="discord-media-attachment-duration-time-display">${this.currentPlaybackPosition}</span>
								<span
									role="separator"
									class="discord-media-attachment-duration-time-display discord-media-attachment-duration-time-separator"
									>/</span
								>
								<span class="discord-media-attachment-duration-time-display">${this.totalMediaDuration}</span>
							</div>
							<div class="discord-media-attachment-horizontal">
								<div class="discord-media-attachment-media-bar-interaction">
									<input
										type="range"
										${We(this.seekSliderRef)}
										class="discord-media-attachment-playback-control"
										@input=${this.handleSeekSliderInput}
										@change=${this.handleSeekSliderChange}
										max="100"
										value="0"
									/>
								</div>
							</div>
							<div class="discord-media-attachment-flex">
								<div class="discord-media-attachment-flex-container">
									<div ${We(this.volumeControlRef)} class="discord-media-attachment-button-slider">
										<div
											class="discord-media-attachment-volume-vertical"
											@mouseenter=${this.handleVolumeVerticalEnter}
											@mouseleave=${this.handleVolumeVerticalLeave}
										>
											<input
												${We(this.volumeControlInputRef)}
												type="range"
												class="discord-media-attachment-volume-slider"
												@input=${this.handleVolumeSliderInput}
												max="100"
												value="100"
											/>
										</div>
									</div>
									<button
										aria-label="Control volume"
										type="button"
										class="discord-media-attachment-button"
										@focus=${this.handleVolumeVerticalFocus}
										@blur=${this.handleVolumeVerticalBlur}
										@mouseover=${this.handleVolumeVerticalEnter}
										@mouseout=${this.handleVolumeVerticalLeave}
										@click=${this.handleClickMuteIcon}
									>
										<div class="discord-media-attachment-button-content">
											${P(this.currentVolume===0||this.isMuted,()=>Ri({class:"discord-media-attachment-button-control-icon"}),()=>P(this.currentVolume<=0.5,()=>Ai({class:"discord-media-attachment-button-control-icon"}),()=>Ni({class:"discord-media-attachment-button-control-icon"})))}
										</div>
									</button>
								</div>
							</div>
						</div>
					</div>
				</div>
			</div>
			<div class="discord-button-download-attachment">
				<a
					class="discord-link-download-attachment"
					aria-label="Download"
					href="${Q(this.href)}"
					rel="noreferrer noopener"
					target="_blank"
					role="button"
					tabindex="0"
				>
					${Qt()}
				</a>
			</div>
		</div>`}constructor(){super(...arguments);rt(this,H)}static{rt(e,s)}};return J=e})();var xl=j`
	<path d="M7.4,11.17,4,8.62,5,7.26l2,1.53L10.64,4l1.36,1Z" fill="currentColor" />
`;function $e(t={}){return g`<svg
		${S(t)}
		class="discord-application-tag-verified"
		aria-label="Verified App"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 16 15.2"
		xmlns="http://www.w3.org/2000/svg"
	>
		${xl}
	</svg>`}var ma=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Bi=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},zl=(()=>{let t=[Z("discord-verified-author-tag")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[];var r=class extends a{static{e=this}static{let _=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean})],v=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],ma(this,null,u,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(f)=>("verified"in f),get:(f)=>f.verified,set:(f,p)=>{f.verified=p}},metadata:_},n,h),ma(this,null,v,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(f)=>("compactMode"in f),get:(f)=>f.compactMode,set:(f,p)=>{f.compactMode=p}},metadata:_},m,o),ma(null,i={value:e},t,{kind:"class",name:e.name,metadata:_},null,s),r=e=i.value,_)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:_})}static styles=F`
		:host {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			margin-left: 4px;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;
			display: inline-flex;
			align-items: center;
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host .discord-application-tag-verified {
			display: inline-block;
			width: 0.9375rem;
			height: 0.9375rem;
			margin-left: -0.25rem;
		}

		:host([compact-mode]) {
			padding-left: 10px;
			padding-right: 4px;
			margin-right: 0.25rem;
			margin-left: 0px !important;
			margin-top: 0px !important;
		}

		:host([compact-mode]) .discord-application-tag-verified {
			margin-right: 0.7em;
			margin-left: -0.7em;
		}
	`;#e=Bi(this,n,!1);get verified(){return this.#e}set verified(_){this.#e=_}#t=(Bi(this,h),Bi(this,m,!1));get compactMode(){return this.#t}set compactMode(_){this.#t=_}render(){return g`${P(this.verified,()=>$e())}App`}constructor(){super(...arguments);Bi(this,o)}static{Bi(e,s)}};return r=e})();var Pr="important",Nr=" !"+Pr,wl=0-Nr.length;class Ar extends Zt{constructor(t){super(t);if(t.type!==oi.ATTRIBUTE||t.name!=="style"||t.strings?.length>2)throw Error("The `styleMap` directive must be used in the `style` attribute and must be the only part in the attribute.")}render(t){return Object.keys(t).reduce((i,s)=>{let e=t[s];if(e==null)return i;return s=s.includes("-")?s:s.replace(/(?:^(webkit|moz|ms|o)|)(?=[A-Z])/g,"-$&").toLowerCase(),i+`${s}:${e};`},"")}update(t,[i]){let{style:s}=t.element;if(this._previousStyleProperties===void 0)return this._previousStyleProperties=new Set(Object.keys(i)),this.render(i);for(let e of this._previousStyleProperties)if(i[e]==null)if(this._previousStyleProperties.delete(e),e.includes("-"))s.removeProperty(e);else s[e]=null;for(let e in i){let a=i[e];if(a!=null){this._previousStyleProperties.add(e);let u=typeof a==="string"&&a.endsWith(Nr);if(e.includes("-")||u)s.setProperty(e,u?a.slice(0,wl):a,u?Pr:"");else s[e]=a}}return tt}}var Ne=Ot(Ar);class Ve extends Error{constructor(t){super(t);this.name="DiscordComponentsError"}}var kl=new Intl.DateTimeFormat("en-US",{day:"2-digit",month:"2-digit",year:"numeric"}),Ml=new Intl.DateTimeFormat("en-US",{hour12:!0,hour:"2-digit",minute:"2-digit"}),Tl=new Intl.DateTimeFormat("en-US",{hour12:!1,hour:"2-digit",minute:"2-digit"}),Cl=(t)=>{if(!(t instanceof Date))return t;return kl.format(t)},El=(t,i=!1)=>{if(!(t instanceof Date))return t;if(i)return Tl.format(t);return Ml.format(t)};function Nt(t,i=!1,s=!1){if(!(t instanceof Date)&&typeof t!=="string")throw TypeError("Timestamp prop must be a Date object or a string.");return i?El(t,s):Cl(t)}var Rr=/\.(?<ext>bmp|jpe?g|png|gif|webp|tiff)$/i;function Br(t){if(!Rr.test(t))throw new Ve(`The url of an image for discord-image-attachment should match the regex ${Rr}`)}var $l=/(?:<(?<animated>a)?:(?<name>\w{2,32}):)?(?<id>\d{17,21})>?/;function hi(t){let i=Yt().emojis?.[t];if(i)return i;let s=$l.exec(t);if(s?.groups){let{name:e,id:a,animated:u}=s.groups;return{name:e,url:`https://cdn.discordapp.com/emojis/${a}.${u?"gif":"png"}`}}return}function Hs(t){if(!t)return;return Or.get(t)??t}var Re=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},be=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Dl=(()=>{let t=[Z("discord-author-info")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[],ke,N=[],z=[];var te=class extends a{static{e=this}static{let re=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b({type:Boolean})],r=[b({type:Boolean})],p=[b({type:Boolean,attribute:"official-app"})],d=[b({type:Boolean})],J=[b({attribute:"role-color"})],L=[b({attribute:"role-icon"})],C=[b({attribute:"role-name"})],fe=[b({attribute:"clan-icon"})],oe=[b({attribute:"clan-tag"})],ne=[b({type:Boolean})],T=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],ke=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Re(this,null,u,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(U)=>("author"in U),get:(U)=>U.author,set:(U,ge)=>{U.author=ge}},metadata:re},n,h),Re(this,null,v,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(U)=>("bot"in U),get:(U)=>U.bot,set:(U,ge)=>{U.bot=ge}},metadata:re},m,o),Re(this,null,r,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(U)=>("server"in U),get:(U)=>U.server,set:(U,ge)=>{U.server=ge}},metadata:re},_,f),Re(this,null,p,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(U)=>("officialApp"in U),get:(U)=>U.officialApp,set:(U,ge)=>{U.officialApp=ge}},metadata:re},c,l),Re(this,null,d,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(U)=>("op"in U),get:(U)=>U.op,set:(U,ge)=>{U.op=ge}},metadata:re},D,H),Re(this,null,J,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(U)=>("roleColor"in U),get:(U)=>U.roleColor,set:(U,ge)=>{U.roleColor=ge}},metadata:re},x,y),Re(this,null,L,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(U)=>("roleIcon"in U),get:(U)=>U.roleIcon,set:(U,ge)=>{U.roleIcon=ge}},metadata:re},I,k),Re(this,null,C,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(U)=>("roleName"in U),get:(U)=>U.roleName,set:(U,ge)=>{U.roleName=ge}},metadata:re},R,ae),Re(this,null,fe,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(U)=>("clanIcon"in U),get:(U)=>U.clanIcon,set:(U,ge)=>{U.clanIcon=ge}},metadata:re},W,E),Re(this,null,oe,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(U)=>("clanTag"in U),get:(U)=>U.clanTag,set:(U,ge)=>{U.clanTag=ge}},metadata:re},ee,G),Re(this,null,ne,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(U)=>("verified"in U),get:(U)=>U.verified,set:(U,ge)=>{U.verified=ge}},metadata:re},B,w),Re(this,null,T,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(U)=>("compactMode"in U),get:(U)=>U.compactMode,set:(U,ge)=>{U.compactMode=ge}},metadata:re},A,de),Re(this,null,ke,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(U)=>("lightTheme"in U),get:(U)=>U.lightTheme,set:(U,ge)=>{U.lightTheme=ge}},metadata:re},N,z),Re(null,i={value:e},t,{kind:"class",name:e.name,metadata:re},null,s),te=e=i.value,re)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:re})}static styles=F`
		:host {
			display: inline-flex;
			align-items: center;
			font-size: 16px;
			text-underline-offset: 1px;
			margin-right: 0.25rem;
		}

		:host .discord-author-username {
			color: #fff;
			font-size: 1em;
			font-weight: 500;
		}

		:host .discord-author-username:hover {
			text-decoration: underline;
			cursor: pointer;
		}

		:host([light-theme]) .discord-author-username {
			color: #23262a;
		}

		:host .discord-clan-tag {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.54);
			color: #fff;
			font-size: 12px;
			font-weight: 500;
			margin-left: 0.25rem;
			border-radius: 4px;
			line-height: 100%;
			text-transform: uppercase;
			display: inline-flex;
			width: max-content;
			gap: 0.25rem;
			justify-content: space-between;
			align-items: center;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			height: 1.2rem;
			min-width: 45px;
			line-height: 1rem !important;
			transition: background-color 100ms ease-in-out;
			cursor: pointer;
		}

		:host .discord-clan-tag:hover {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.34);
		}

		:host([light-theme]) .discord-clan-tag {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.09);
			color: #000;
		}

		:host([light-theme]) .discord-clan-tag:hover {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host([compact-mode]) .discord-clan-tag {
			margin-left: 0rem;
		}

		:host .discord-clan-tag span,
		:host .discord-clan-tag svg,
		:host .discord-clan-tag img {
			user-select: none;
			-webkit-user-select: none;
		}

		:host .discord-application-tag {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: inline-flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host .discord-official-application {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.625em;
			margin-left: 4px;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host([compact-mode]) .discord-official-application {
			margin-right: 5px;
			margin-left: 0px !important;
		}

		:host .discord-application-tag.discord-application-tag-op {
			background-color: #c9cdfb;
			color: #4752c4;
			border-radius: 0.4rem;
		}

		:host .discord-author-role-icon {
			margin-left: 0.25rem;
			vertical-align: top;
			height: calc(1rem + 4px);
			width: calc(1rem + 4px);
		}

		:host([compact-mode]) .discord-author-username {
			margin-right: 0.25rem;
		}

		:host([compact-mode]) .discord-application-tag {
			padding-left: 10px;
			padding-right: 4px;
			margin-right: 0.25rem;
		}
	`;#e=be(this,n,void 0);get author(){return this.#e}set author(re){this.#e=re}#t=(be(this,h),be(this,m,!1));get bot(){return this.#t}set bot(re){this.#t=re}#i=(be(this,o),be(this,_,!1));get server(){return this.#i}set server(re){this.#i=re}#s=(be(this,f),be(this,c,!1));get officialApp(){return this.#s}set officialApp(re){this.#s=re}#a=(be(this,l),be(this,D,!1));get op(){return this.#a}set op(re){this.#a=re}#r=(be(this,H),be(this,x,void 0));get roleColor(){return this.#r}set roleColor(re){this.#r=re}#o=(be(this,y),be(this,I,void 0));get roleIcon(){return this.#o}set roleIcon(re){this.#o=re}#l=(be(this,k),be(this,R,void 0));get roleName(){return this.#l}set roleName(re){this.#l=re}#n=(be(this,ae),be(this,W,void 0));get clanIcon(){return this.#n}set clanIcon(re){this.#n=re}#c=(be(this,E),be(this,ee,void 0));get clanTag(){return this.#c}set clanTag(re){this.#c=re}#h=(be(this,G),be(this,B,!1));get verified(){return this.#h}set verified(re){this.#h=re}#d=(be(this,w),be(this,A,!1));get compactMode(){return this.#d}set compactMode(re){this.#d=re}#m=(be(this,de),be(this,N,!1));get lightTheme(){return this.#m}set lightTheme(re){this.#m=re}render(){let re=Hs(this.clanIcon),U=this.clanTag?.slice(0,4);return g`${P(this.compactMode,()=>null,()=>g`<span class="discord-author-username" style="${Ne({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${P(this.roleIcon&&!this.compactMode,()=>g`<img
					class="discord-author-role-icon"
					src=${Q(this.roleIcon)}
					height="20"
					width="20"
					alt=${Q(this.roleName)}
					draggable="false"
				/>`)}
		${P(this.bot&&!this.server&&!this.officialApp,()=>g`<discord-verified-author-tag .verified=${this.verified}></discord-verified-author-tag>`)}
		${P(this.server&&!this.bot&&!this.officialApp,()=>g`<span class="discord-application-tag">Server</span>`)}
		${P(this.officialApp&&!this.server&&!this.bot,()=>g`<span class="discord-official-application">${$e()}OFFICIAL</span>`)}
		${P(this.op,()=>g`<span class="discord-application-tag discord-application-tag-op">OP</span>`)}
		${P(this.compactMode,()=>g`<span class="discord-author-username" style="${Ne({color:this.roleColor??void 0})}">${this.author}</span>`)}
		${P(this.clanIcon&&this.clanTag&&this.clanTag?.length>0,()=>g`
				<span class="discord-clan-tag">
					${re==="string"?g`<img srcset=${Q(re)} alt=${Q(U)} width="12" height="12" draggable="false" />`:re}
					<span>${U}</span>
				</span>
			`)} `}constructor(){super(...arguments);be(this,z)}static{be(e,s)}};return te=e})();var jl=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Sl=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Hl=(()=>{let t=[Z("discord-bold")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(jl(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host > strong {
			font-weight: 700;
		}
	`;render(){return g`
			<strong>
				<slot></slot>
			</strong>
		`}static{Sl(e,s)}};return u=e})();var Vl=j`
	<path
		fill="currentColor"
		d="M10 5V3H5.375C4.06519 3 3 4.06519 3 5.375V18.625C3 19.936 4.06519 21 5.375 21H18.625C19.936 21 21 19.936 21 18.625V14H19V19H5V5H10Z"
	/>
	<path fill="currentColor" d="M21 2.99902H14V4.99902H17.586L9.29297 13.292L10.707 14.706L19 6.41302V9.99902H21V2.99902Z"
	/>
`;function pa(t={}){return g`<svg ${S(t)} class="discord-button-launch" aria-hidden="false" width="16" height="16" viewBox="0 0 24 24">
		${Vl}
	</svg>`}var Gt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ze=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Ll=(()=>{let t=[Z("discord-button")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[];var L=class extends a{static{e=this}static{let I=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({reflect:!0,attribute:"emoji"})],v=[b({reflect:!0,attribute:"emoji-name"})],r=[b({reflect:!0,attribute:"url"})],p=[b({type:Boolean,reflect:!0,attribute:"disabled"})],d=[b({reflect:!0,attribute:"type"})],J=[b({reflect:!0,attribute:"modal-id"})],Gt(this,null,u,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(k)=>("emoji"in k),get:(k)=>k.emoji,set:(k,C)=>{k.emoji=C}},metadata:I},n,h),Gt(this,null,v,{kind:"accessor",name:"emojiName",static:!1,private:!1,access:{has:(k)=>("emojiName"in k),get:(k)=>k.emojiName,set:(k,C)=>{k.emojiName=C}},metadata:I},m,o),Gt(this,null,r,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(k)=>("url"in k),get:(k)=>k.url,set:(k,C)=>{k.url=C}},metadata:I},_,f),Gt(this,null,p,{kind:"accessor",name:"disabled",static:!1,private:!1,access:{has:(k)=>("disabled"in k),get:(k)=>k.disabled,set:(k,C)=>{k.disabled=C}},metadata:I},c,l),Gt(this,null,d,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(k)=>("type"in k),get:(k)=>k.type,set:(k,C)=>{k.type=C}},metadata:I},D,H),Gt(this,null,J,{kind:"accessor",name:"modalId",static:!1,private:!1,access:{has:(k)=>("modalId"in k),get:(k)=>k.modalId,set:(k,C)=>{k.modalId=C}},metadata:I},x,y),Gt(null,i={value:e},t,{kind:"class",name:e.name,metadata:I},null,s),L=e=i.value,I)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:I})}static styles=F`
		:host > *:first-child {
			display: flex;
			justify-content: center;
			align-items: center;
			cursor: pointer;
			margin: 4px 8px 4px 0;
			padding: 2px 16px;
			width: auto;
			height: 32px;
			min-width: 60px;
			min-height: 32px;
			-webkit-transition:
				background-color 0.17s ease,
				color 0.17s ease;
			transition:
				background-color 0.17s ease,
				color 0.17s ease;
			border-radius: 3px;
			font-size: 14px;
			font-weight: 500;
			line-height: 16px;
			text-decoration: none !important;
			/* CSS Reset to unset button styling */
			border-width: unset;
			border-style: unset;
			border-color: unset;
			border-image: unset;
			box-sizing: unset;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
		}

		.success {
			color: #fff;
			background-color: #3ba55d;
		}

		.success.hoverable:hover {
			background-color: #2d7d46;
		}

		.destructive {
			color: #fff;
			background-color: #ed4245;
		}

		.destructive.hoverable:hover {
			background-color: #c03537;
		}

		.primary {
			color: #fff;
			background-color: #5865f2;
		}

		.primary.hoverable:hover {
			background-color: #4752c4;
		}

		.secondary {
			color: #fff;
			background-color: #4f545c;
		}

		.secondary.hoverable:hover {
			background-color: #5d6269;
		}

		.disabled {
			cursor: not-allowed !important;
			opacity: 0.5;
		}

		.launch {
			margin-left: 8px;
		}

		.emoji {
			margin-right: 4px;
			object-fit: contain;
			width: 1.375em;
			height: 1.375em;
			vertical-align: bottom;
		}
	`;#e=Ze(this,n,void 0);get emoji(){return this.#e}set emoji(I){this.#e=I}#t=(Ze(this,h),Ze(this,m,"emoji"));get emojiName(){return this.#t}set emojiName(I){this.#t=I}#i=(Ze(this,o),Ze(this,_,void 0));get url(){return this.#i}set url(I){this.#i=I}#s=(Ze(this,f),Ze(this,c,!1));get disabled(){return this.#s}set disabled(I){this.#s=I}#a=(Ze(this,l),Ze(this,D,"secondary"));get type(){return this.#a}set type(I){this.#a=I}#r=(Ze(this,H),Ze(this,x,void 0));get modalId(){return this.#r}set modalId(I){this.#r=I}validButtonTypes=(Ze(this,y),new Set(["primary","secondary","success","destructive"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordButton `type` prop must be a string.");else if(!this.validButtonTypes.has(this.type))throw RangeError("DiscordButton `type` prop must be one of: 'primary', 'secondary', 'success', 'destructive'")}}checkParentElement(){if(this.parentElement?.tagName.toLowerCase()!=="discord-action-row")throw new Ve("All <discord-button> components must be direct children of <discord-action-row>.")}handleButtonClick(){if(this.modalId){let I=this.parentElement?.parentElement?.parentElement?.parentElement;if(I?.tagName?.toLowerCase()==="discord-messages"){let k=I?.querySelector("discord-modal"),C=k?.shadowRoot?.querySelector(`dialog#${this.modalId}`),R=C?.querySelector("div.discord-modal-box");if(C instanceof HTMLDialogElement&&R instanceof HTMLDivElement){if(C.showModal(),R.style.display="flex",k){let ae=globalThis.getComputedStyle(globalThis.document.body).overflow;k.originalBodyOverflow=ae,globalThis.document.body.style.overflow="hidden"}}}}}render(){this.checkType(),this.checkParentElement();let I=this.url&&!this.disabled,k=g`
			${P(this.emoji,()=>g`<img src=${this.emoji} alt=${this.emojiName} draggable="true" class="emoji" />`)}
			<span>
				<slot></slot>
			</span>
			${P(this.url,()=>pa())}
		`;if(I)return g`<a class="secondary" href=${this.url} target="_blank" rel="noopener noreferrer">${k}</a>`;return g`<button
			class=${ue({[this.type]:!0,disabled:this.disabled,hoverable:!this.disabled})}
			@click=${this.handleButtonClick}
		>
			${k}
		</button>`}static{Ze(e,s)}};return L=e})();var Vs=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Jt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Il=(()=>{let t=[Z("discord-code")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[];var p=class extends a{static{e=this}static{let c=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean,reflect:!0})],v=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],r=[b({type:Boolean,reflect:!0})],Vs(this,null,u,{kind:"accessor",name:"multiline",static:!1,private:!1,access:{has:(l)=>("multiline"in l),get:(l)=>l.multiline,set:(l,d)=>{l.multiline=d}},metadata:c},n,h),Vs(this,null,v,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(l)=>("lightTheme"in l),get:(l)=>l.lightTheme,set:(l,d)=>{l.lightTheme=d}},metadata:c},m,o),Vs(this,null,r,{kind:"accessor",name:"embed",static:!1,private:!1,access:{has:(l)=>("embed"in l),get:(l)=>l.embed,set:(l,d)=>{l.embed=d}},metadata:c},_,f),Vs(null,i={value:e},t,{kind:"class",name:e.name,metadata:c},null,s),p=e=i.value,c)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:c})}static styles=F`
		:host {
			background-color: #2f3136;
			white-space: break-spaces;
			font-family:
				Consolas,
				Andale Mono WT,
				Andale Mono,
				Lucida Console,
				Lucida Sans Typewriter,
				DejaVu Sans Mono,
				Bitstream Vera Sans Mono,
				Liberation Mono,
				Nimbus Mono L,
				Monaco,
				Courier New,
				Courier,
				monospace;
			border-radius: 3px;
		}

		code {
			padding: 0.2em;
			margin: -0.2em;
			border-radius: 3px;
			border: none;
			font-size: 85%;
			text-indent: 0;
			white-space: pre-wrap;
		}

		:host([multiline]) code {
			display: block;
			width: 90%;
			font-size: 0.875rem;
			line-height: 1.125rem;
			padding: 0.5em;
			background: #2b2d31;
			border: 1px solid #1e1f22;
		}

		:host([embed]) code {
			background-color: #1e1f22;
		}

		:host([embed][multiline]) code {
			display: block;
			width: 100%;
			padding: 7px;
			border-radius: 4px;
			background: #1e1f22;
		}

		:host([light-theme]) code {
			border-color: #e3e5e8;
			background-color: #f2f3f5;
		}

		:host([light-theme][embed]) code {
			background-color: #e3e5e8;
		}
	`;#e=Jt(this,n,!1);get multiline(){return this.#e}set multiline(c){this.#e=c}#t=(Jt(this,h),Jt(this,m,!1));get lightTheme(){return this.#t}set lightTheme(c){this.#t=c}#i=(Jt(this,o),Jt(this,_,!1));get embed(){return this.#i}set embed(c){this.#i=c}render(){if(this.multiline)return g`<discord-pre ?embed=${this.embed}
				><code><slot></slot></code
			></discord-pre>`;return g`<code><slot></slot></code>`}constructor(){super(...arguments);Jt(this,f)}static{Jt(e,s)}};return p=e})();var Ol=j`
	<path
		fill="currentColor"
		d="M56 50.6667V13.3333C56 10.4 53.6 8 50.6667 8H13.3333C10.4 8 8 10.4 8 13.3333V50.6667C8 53.6 10.4 56 13.3333 56H50.6667C53.6 56 56 53.6 56 50.6667ZM22.6667 36L29.3333 44.0267L38.6667 32L50.6667 48H13.3333L22.6667 36Z"
	/>
`;function Ui(t={}){return g`<svg ${S(t)} aria-hidden="false" width="64" height="64" viewBox="0 0 64 64">${Ol}</svg>`}var Pl=j`
	<path
		fill="currentColor"
		fill-rule="evenodd"
		clip-rule="evenodd"
		d="M5 3C3.89543 3 3 3.89543 3 5V19C3 20.1046 3.89543 21 5 21H19C20.1046 21 21 20.1046 21 19V5C21 3.89543 20.1046 3 19 3H5ZM16.8995 8.41419L15.4853 6.99998L7 15.4853L8.41421 16.8995L16.8995 8.41419Z"
	/>
`;function Fi(t){return g`<svg ${S(t||{})} class="discord-command-icon" aria-hidden="false" width="24" height="24" viewBox="0 0 24 24">
		${Pl}
	</svg>`}var Nl=j`
	<path
		d="M0.809739 3.59646L5.12565 0.468433C5.17446 0.431163 5.23323 0.408043 5.2951 0.401763C5.35698 0.395482 5.41943 0.406298 5.4752 0.432954C5.53096 0.45961 5.57776 0.50101 5.61013 0.552343C5.64251 0.603676 5.65914 0.662833 5.6581 0.722939V2.3707C10.3624 2.3707 11.2539 5.52482 11.3991 7.21174C11.4028 7.27916 11.3848 7.34603 11.3474 7.40312C11.3101 7.46021 11.2554 7.50471 11.1908 7.53049C11.1262 7.55626 11.0549 7.56204 10.9868 7.54703C10.9187 7.53201 10.857 7.49695 10.8104 7.44666C8.72224 5.08977 5.6581 5.63359 5.6581 5.63359V7.28135C5.65831 7.34051 5.64141 7.39856 5.60931 7.44894C5.5772 7.49932 5.53117 7.54004 5.4764 7.5665C5.42163 7.59296 5.3603 7.60411 5.29932 7.59869C5.23834 7.59328 5.18014 7.57151 5.13128 7.53585L0.809739 4.40892C0.744492 4.3616 0.691538 4.30026 0.655067 4.22975C0.618596 4.15925 0.599609 4.08151 0.599609 4.00269C0.599609 3.92386 0.618596 3.84612 0.655067 3.77562C0.691538 3.70511 0.744492 3.64377 0.809739 3.59646Z"
		fill="currentColor"
	/>
`;function fa(t={}){return g`<svg ${S(t)} class="discord-reply-icon" aria-hidden="false" width="12" height="8" viewBox="0 0 12 8">${Nl}</svg>`}var De=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ve=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ua=(()=>{let t=[Z("discord-reply")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[],ke,N=[],z=[],te,re=[],U=[],ge,wt=[],kt=[],Mt,Tt=[],Ct=[],Et,$t=[],Dt=[],jt,St=[],Ht=[];var Vt=class extends a{static{e=this}static{let ie=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b()],p=[b({type:Boolean})],d=[b({type:Boolean})],J=[b({type:Boolean,attribute:"official-app"})],L=[b({type:Boolean})],C=[b({type:Boolean})],fe=[b({type:Boolean})],oe=[b({attribute:"role-color"})],ne=[b({type:Boolean})],T=[b({type:Boolean})],ke=[b({type:Boolean})],te=[b({attribute:"clan-icon"})],ge=[b({attribute:"clan-tag"})],Mt=[b({type:Boolean,reflect:!0})],Et=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],jt=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],De(this,null,u,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(O)=>("profile"in O),get:(O)=>O.profile,set:(O,le)=>{O.profile=le}},metadata:ie},n,h),De(this,null,v,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(O)=>("author"in O),get:(O)=>O.author,set:(O,le)=>{O.author=le}},metadata:ie},m,o),De(this,null,r,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(O)=>("avatar"in O),get:(O)=>O.avatar,set:(O,le)=>{O.avatar=le}},metadata:ie},_,f),De(this,null,p,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(O)=>("bot"in O),get:(O)=>O.bot,set:(O,le)=>{O.bot=le}},metadata:ie},c,l),De(this,null,d,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(O)=>("server"in O),get:(O)=>O.server,set:(O,le)=>{O.server=le}},metadata:ie},D,H),De(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(O)=>("officialApp"in O),get:(O)=>O.officialApp,set:(O,le)=>{O.officialApp=le}},metadata:ie},x,y),De(this,null,L,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(O)=>("op"in O),get:(O)=>O.op,set:(O,le)=>{O.op=le}},metadata:ie},I,k),De(this,null,C,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(O)=>("verified"in O),get:(O)=>O.verified,set:(O,le)=>{O.verified=le}},metadata:ie},R,ae),De(this,null,fe,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(O)=>("edited"in O),get:(O)=>O.edited,set:(O,le)=>{O.edited=le}},metadata:ie},W,E),De(this,null,oe,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(O)=>("roleColor"in O),get:(O)=>O.roleColor,set:(O,le)=>{O.roleColor=le}},metadata:ie},ee,G),De(this,null,ne,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(O)=>("command"in O),get:(O)=>O.command,set:(O,le)=>{O.command=le}},metadata:ie},B,w),De(this,null,T,{kind:"accessor",name:"attachment",static:!1,private:!1,access:{has:(O)=>("attachment"in O),get:(O)=>O.attachment,set:(O,le)=>{O.attachment=le}},metadata:ie},A,de),De(this,null,ke,{kind:"accessor",name:"mentions",static:!1,private:!1,access:{has:(O)=>("mentions"in O),get:(O)=>O.mentions,set:(O,le)=>{O.mentions=le}},metadata:ie},N,z),De(this,null,te,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(O)=>("clanIcon"in O),get:(O)=>O.clanIcon,set:(O,le)=>{O.clanIcon=le}},metadata:ie},re,U),De(this,null,ge,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(O)=>("clanTag"in O),get:(O)=>O.clanTag,set:(O,le)=>{O.clanTag=le}},metadata:ie},wt,kt),De(this,null,Mt,{kind:"accessor",name:"deleted",static:!1,private:!1,access:{has:(O)=>("deleted"in O),get:(O)=>O.deleted,set:(O,le)=>{O.deleted=le}},metadata:ie},Tt,Ct),De(this,null,Et,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(O)=>("lightTheme"in O),get:(O)=>O.lightTheme,set:(O,le)=>{O.lightTheme=le}},metadata:ie},$t,Dt),De(this,null,jt,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(O)=>("compactMode"in O),get:(O)=>O.compactMode,set:(O,le)=>{O.compactMode=le}},metadata:ie},St,Ht),De(null,i={value:e},t,{kind:"class",name:e.name,metadata:ie},null,s),Vt=e=i.value,ie)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:ie})}static styles=F`
		:host {
			color: #b9bbbe;
			display: flex;
			font-size: 0.875rem;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;

			padding-top: 2px;
			margin-left: 56px;
			margin-bottom: 4px;
			align-items: center;
			line-height: 1.125rem;
			position: relative;
			white-space: pre;
			user-select: none;
		}

		:host([light-theme]) {
			color: #4f5660;
		}

		:host([compact-mode]),
		:host([deleted]) {
			margin-left: 62px;
			margin-bottom: 0;
		}

		:host:before {
			content: '';
			display: block;
			position: absolute;
			top: 50%;
			right: 100%;
			bottom: 0;
			left: -36px;
			margin-right: 4px;
			margin-top: -1px;
			margin-left: -1px;
			margin-bottom: -2px;
			border-left: 2px solid #4f545c !important;
			border-bottom: 0 solid #4f545c !important;
			border-right: 0 solid #4f545c !important;
			border-top: 2px solid #4f545c !important;
			border-top-left-radius: 6px;
		}

		:host([light-theme]):before {
			border-color: #747f8d !important;
		}

		.discord-replied-message-avatar,
		.discord-reply-badge {
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			width: 16px;
			height: 16px;
			border-radius: 50%;
			user-select: none;
			margin-right: 0.25rem;
		}

		.discord-reply-badge {
			display: flex;
			align-items: center;
			justify-content: center;
			color: #b9bbbe;
			background: #202225;
		}

		:host([light-theme]) .discord-reply-badge {
			color: #4f5660;
			background: #e3e5e8;
		}

		:host .discord-clan-tag {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.8);
			color: #fff;
			font-size: 12px;
			font-weight: 500;
			margin-right: 0.25rem;
			border-radius: 4px;
			line-height: 100%;
			text-transform: uppercase;
			justify-content: space-between;
			display: inline-flex;
			align-items: center;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			height: 1.2rem;
			opacity: 0.55;
			transition: background-color 100ms ease-in-out;
			cursor: pointer;
		}

		:host .discord-clan-tag:hover {
			background-color: oklab(0.431937 0.00109309 -0.0132537 / 0.5);
		}

		:host([light-theme]) .discord-clan-tag {
			opacity: 0.65;
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.09);
			color: #000;
		}

		:host([light-theme]) .discord-clan-tag:hover {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host .discord-clan-tag svg,
		:host .discord-clan-tag img {
			display: inline-flex;
			align-items: center;
			margin-right: 0.25rem;
			right: 0.25rem;
		}

		:host .discord-clan-tag span {
			display: inline-flex;
			align-items: center;
			user-select: none;
			-webkit-user-select: none;
			line-height: 1rem !important;
		}

		.discord-application-tag {
			background-color: hsl(235, 85.6%, 64.7%);
			color: #fff;
			font-size: 0.625rem;
			margin-right: 0.25rem;
			line-height: 100%;
			text-transform: uppercase;

			/* Use flex layout to ensure both verified icon and "BOT" text are aligned to center */
			display: flex;
			align-items: center;

			/* Styling taken through Inspect Element on Discord client for Windows */
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host([compact-mode]) .discord-application-tag {
			margin-right: 0.25rem;
		}

		.discord-application-tag .discord-application-tag-verified {
			width: 0.9375rem;
			height: 0.9375rem;
			margin-left: -0.1rem;
		}

		.discord-application-tag.discord-application-tag-op {
			background-color: #c9cdfb;
			color: #4752c4;
			border-radius: 0.4rem;
		}

		.discord-replied-message-username {
			flex-shrink: 0;
			font-size: inherit;
			line-height: inherit;
			margin-right: 0.25rem;
			opacity: 0.64;
			font-weight: 500;
			color: #fff;
		}

		.discord-replied-message-username:hover {
			text-decoration: underline;
			cursor: pointer;
		}

		.discord-replied-message-content {
			color: inherit;
			font-size: inherit;
			line-height: inherit;
			white-space: pre;
			text-overflow: ellipsis;
			user-select: none;
			cursor: pointer;
		}

		.discord-replied-deleted-message-content {
			color: inherit;
			font-size: inherit;
			line-height: inherit;
			white-space: pre;
			text-overflow: ellipsis;
		}

		.discord-message-edited {
			color: #72767d;
			font-size: 10px;
		}

		:host([light-theme]) .discord-message-edited {
			color: #99aab5;
		}

		.discord-replied-message-content:hover {
			color: #fff;
		}

		:host([light-theme]) .discord-replied-message-content:hover {
			color: #000;
		}

		:host .discord-replied-message-content .discord-message-edited {
			margin-left: 0.25rem;
		}

		.discord-replied-message-content-icon {
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			width: 20px;
			height: 20px;
			margin-left: 4px;
		}
	`;#e=ve(this,n,void 0);get profile(){return this.#e}set profile(ie){this.#e=ie}#t=(ve(this,h),ve(this,m,"User"));get author(){return this.#t}set author(ie){this.#t=ie}#i=(ve(this,o),ve(this,_,void 0));get avatar(){return this.#i}set avatar(ie){this.#i=ie}#s=(ve(this,f),ve(this,c,!1));get bot(){return this.#s}set bot(ie){this.#s=ie}#a=(ve(this,l),ve(this,D,!1));get server(){return this.#a}set server(ie){this.#a=ie}#r=(ve(this,H),ve(this,x,!1));get officialApp(){return this.#r}set officialApp(ie){this.#r=ie}#o=(ve(this,y),ve(this,I,!1));get op(){return this.#o}set op(ie){this.#o=ie}#l=(ve(this,k),ve(this,R,!1));get verified(){return this.#l}set verified(ie){this.#l=ie}#n=(ve(this,ae),ve(this,W,!1));get edited(){return this.#n}set edited(ie){this.#n=ie}#c=(ve(this,E),ve(this,ee,void 0));get roleColor(){return this.#c}set roleColor(ie){this.#c=ie}#h=(ve(this,G),ve(this,B,!1));get command(){return this.#h}set command(ie){this.#h=ie}#d=(ve(this,w),ve(this,A,!1));get attachment(){return this.#d}set attachment(ie){this.#d=ie}#m=(ve(this,de),ve(this,N,!1));get mentions(){return this.#m}set mentions(ie){this.#m=ie}#p=(ve(this,z),ve(this,re,void 0));get clanIcon(){return this.#p}set clanIcon(ie){this.#p=ie}#f=(ve(this,U),ve(this,wt,void 0));get clanTag(){return this.#f}set clanTag(ie){this.#f=ie}#u=(ve(this,kt),ve(this,Tt,!1));get deleted(){return this.#u}set deleted(ie){this.#u=ie}#g=(ve(this,Ct),ve(this,$t,!1));get lightTheme(){return this.#g}set lightTheme(ie){this.#g=ie}#v=(ve(this,Dt),ve(this,St,!1));get compactMode(){return this.#v}set compactMode(ie){this.#v=ie}resolveAvatar(ie){return He[ie]??ie??He.default}render(){let ie={author:this.author,bot:this.bot,verified:this.verified,officialApp:this.officialApp,op:this.op,server:this.server,roleColor:this.roleColor,clanIcon:this.clanIcon,clanTag:this.clanTag},O=Reflect.get(it,this.profile)??{},le={...ie,...O,avatar:this.resolveAvatar(O.avatar??this.avatar)},gt=Hs(le.clanIcon),Lt=le.clanTag?.slice(0,4),Rt=g`
			${P(le.bot&&!le.server&&!le.officialApp,()=>g`<span class="discord-application-tag">${le.verified?$e():""}App</span>`)}
			${P(le.server&&!le.bot&&!le.officialApp,()=>g`<span class="discord-application-tag">Server</span>`)}
			${P(le.officialApp&&!le.server&&!le.bot,()=>g`<span class="discord-application-tag">${$e()}OFFICIAL</span>`)}
		`;return g`${P(this.compactMode||this.deleted,()=>g`<div class="discord-reply-badge">${fa()}</div>`,()=>g`<img class="discord-replied-message-avatar" src="${Q(le.avatar)}" alt="${Q(le.author)}" />`)}
		${P(this.deleted,()=>g`<div class="discord-replied-deleted-message-content"><em>Original message was deleted</em></div>`,()=>g`${Rt}
					<span class="discord-replied-message-username" style=${Ne({color:le.roleColor})}
						>${P(this.mentions,()=>"@")}${le.author}</span
					>
					${P(le.clanIcon&&le.clanTag&&le.clanTag?.length>0,()=>g`<span class="discord-clan-tag">
								${gt==="string"?g`<img
											srcset=${Q(gt)}
											alt=${Q(Lt)}
											width="12"
											height="12"
											draggable="false"
										/>`:gt}
								<span>${Lt}</span>
							</span>`)}
					<!-- display: inline -->
					<div class="discord-replied-message-content"
						><slot></slot>${P(this.edited,()=>g`<span class="discord-message-edited">(edited)</span>`)}</div
					>
					${P(this.command,()=>Fi({class:"discord-replied-message-content-icon"}),()=>P(this.attachment,()=>Ui({class:"discord-replied-message-content-icon"})))}`)}`}constructor(){super(...arguments);ve(this,Ht)}static{ve(e,s)}};return Vt=e})();var Al=j`
	<path d="M4.61241 0L6 0.845294L1.38759 10L0 9.15471L4.61241 0Z" fill="currentColor" />
`;function ga(t={}){return g`<svg ${S(t)} class="discord-command-icon" aria-hidden="false" width="6" height="10" viewBox="0 0 6 10" fill="none">
		${Al}
	</svg>`}var Rl=j`
	<path fill="currentColor" d="M2.06 7.61c-.25.95.31 1.92 1.26 2.18l4.3 1.15c.94.25 1.91-.31 2.17-1.26l1.15-4.3c.25-.94-.31-1.91-1.26-2.17l-4.3-1.15c-.94-.25-1.91.31-2.17 1.26l-1.15 4.3ZM12.98 7.87a2 2 0 0 0 1.75 2.95H20a2 2 0 0 0 1.76-2.95l-2.63-4.83a2 2 0 0 0-3.51 0l-2.63 4.83ZM5.86 13.27a.89.89 0 0 1 1.28 0l.75.77a.9.9 0 0 0 .54.26l1.06.12c.5.06.85.52.8 1.02l-.13 1.08c-.02.2.03.42.14.6l.56.92c.27.43.14 1-.28 1.26l-.9.58a.92.92 0 0 0-.37.48l-.36 1.02a.9.9 0 0 1-1.15.57l-1-.36a.89.89 0 0 0-.6 0l-1 .36a.9.9 0 0 1-1.15-.57l-.36-1.02a.92.92 0 0 0-.37-.48l-.9-.58a.93.93 0 0 1-.28-1.26l.56-.93c.11-.17.16-.38.14-.59l-.12-1.08c-.06-.5.3-.96.8-1.02l1.05-.12a.9.9 0 0 0 .54-.26l.75-.77ZM18.52 13.71a1.1 1.1 0 0 0-2.04 0l-.46 1.24c-.19.5-.57.88-1.07 1.07l-1.24.46a1.1 1.1 0 0 0 0 2.04l1.24.46c.5.19.88.57 1.07 1.07l.46 1.24c.35.95 1.7.95 2.04 0l.46-1.24c.19-.5.57-.88 1.07-1.07l1.24-.46a1.1 1.1 0 0 0 0-2.04l-1.24-.46a1.8 1.8 0 0 1-1.07-1.07l-.46-1.24Z">
	</path>
`;function va(t={}){return g`<svg ${S(t)} class="discord-command-icon-name" aria-hidden="false" width="10" height="10" viewBox="0 0 24 24" fill="none">
		${Rl}
	</svg>`}var Bl=j`
	<path fill="currentColor" d="M5.3 9.3a1 1 0 0 1 1.4 0l5.3 5.29 5.3-5.3a1 1 0 1 1 1.4 1.42l-6 6a1 1 0 0 1-1.4 0l-6-6a1 1 0 0 1 0-1.42Z"></path>
`;function di(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
		${Bl}
	</svg>`}var Ul=j`
	<path fill="color-mix( in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%" d="M12 22a10 10 0 1 0-8.45-4.64c.13.19.11.44-.04.61l-2.06 2.37A1 1 0 0 0 2.2 22H12Z" class="">
    </path>
`;function _a(t={}){return g`<svg ${S(t)} aria-hidden="false" width="16" height="16" viewBox="0 0 24 24" fill="none">${Ul}</svg>`}var Te=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},pe=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Fl=(()=>{let t=[Z("discord-command")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[],ke,N=[],z=[],te,re=[],U=[],ge,wt=[],kt=[],Mt,Tt=[],Ct=[],Et,$t=[],Dt=[],jt,St=[],Ht=[],Vt,ie=[],O=[],le,gt=[],Lt=[];var Rt=class extends a{static{e=this}static{let K=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({attribute:"profile"})],v=[b({attribute:"author"})],r=[b({attribute:"avatar"})],p=[b({attribute:"role-color"})],d=[b({attribute:"command"})],J=[b({attribute:"type"})],L=[b({attribute:"context-user-profile"})],C=[b({attribute:"context-user-name"})],fe=[b({attribute:"context-user-image"})],oe=[b({attribute:"context-user-role-color"})],ne=[b({type:Boolean,attribute:"context-user-bot"})],T=[b({type:Boolean,attribute:"context-user-bot-verified"})],ke=[b({type:Boolean,attribute:"context-command-reply"})],te=[b({type:Boolean,attribute:"context-attachment-reply"})],ge=[b({type:String,attribute:"context-message-reply"})],Mt=[b({type:Boolean,attribute:"context-message-deleted"})],Et=[b({type:Boolean,attribute:"context-user-application-official"})],jt=[b({type:Boolean,attribute:"context-user-server"})],Vt=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],le=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Te(this,null,u,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(V)=>("profile"in V),get:(V)=>V.profile,set:(V,me)=>{V.profile=me}},metadata:K},n,h),Te(this,null,v,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(V)=>("author"in V),get:(V)=>V.author,set:(V,me)=>{V.author=me}},metadata:K},m,o),Te(this,null,r,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(V)=>("avatar"in V),get:(V)=>V.avatar,set:(V,me)=>{V.avatar=me}},metadata:K},_,f),Te(this,null,p,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(V)=>("roleColor"in V),get:(V)=>V.roleColor,set:(V,me)=>{V.roleColor=me}},metadata:K},c,l),Te(this,null,d,{kind:"accessor",name:"command",static:!1,private:!1,access:{has:(V)=>("command"in V),get:(V)=>V.command,set:(V,me)=>{V.command=me}},metadata:K},D,H),Te(this,null,J,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(V)=>("type"in V),get:(V)=>V.type,set:(V,me)=>{V.type=me}},metadata:K},x,y),Te(this,null,L,{kind:"accessor",name:"contextUserProfile",static:!1,private:!1,access:{has:(V)=>("contextUserProfile"in V),get:(V)=>V.contextUserProfile,set:(V,me)=>{V.contextUserProfile=me}},metadata:K},I,k),Te(this,null,C,{kind:"accessor",name:"contextUserName",static:!1,private:!1,access:{has:(V)=>("contextUserName"in V),get:(V)=>V.contextUserName,set:(V,me)=>{V.contextUserName=me}},metadata:K},R,ae),Te(this,null,fe,{kind:"accessor",name:"contextUserAvatar",static:!1,private:!1,access:{has:(V)=>("contextUserAvatar"in V),get:(V)=>V.contextUserAvatar,set:(V,me)=>{V.contextUserAvatar=me}},metadata:K},W,E),Te(this,null,oe,{kind:"accessor",name:"contextUserRoleColor",static:!1,private:!1,access:{has:(V)=>("contextUserRoleColor"in V),get:(V)=>V.contextUserRoleColor,set:(V,me)=>{V.contextUserRoleColor=me}},metadata:K},ee,G),Te(this,null,ne,{kind:"accessor",name:"contextUserBot",static:!1,private:!1,access:{has:(V)=>("contextUserBot"in V),get:(V)=>V.contextUserBot,set:(V,me)=>{V.contextUserBot=me}},metadata:K},B,w),Te(this,null,T,{kind:"accessor",name:"contextUserBotVerified",static:!1,private:!1,access:{has:(V)=>("contextUserBotVerified"in V),get:(V)=>V.contextUserBotVerified,set:(V,me)=>{V.contextUserBotVerified=me}},metadata:K},A,de),Te(this,null,ke,{kind:"accessor",name:"contextCommandReply",static:!1,private:!1,access:{has:(V)=>("contextCommandReply"in V),get:(V)=>V.contextCommandReply,set:(V,me)=>{V.contextCommandReply=me}},metadata:K},N,z),Te(this,null,te,{kind:"accessor",name:"contextAttachmentReply",static:!1,private:!1,access:{has:(V)=>("contextAttachmentReply"in V),get:(V)=>V.contextAttachmentReply,set:(V,me)=>{V.contextAttachmentReply=me}},metadata:K},re,U),Te(this,null,ge,{kind:"accessor",name:"contextMessageReply",static:!1,private:!1,access:{has:(V)=>("contextMessageReply"in V),get:(V)=>V.contextMessageReply,set:(V,me)=>{V.contextMessageReply=me}},metadata:K},wt,kt),Te(this,null,Mt,{kind:"accessor",name:"contextMessageDeleted",static:!1,private:!1,access:{has:(V)=>("contextMessageDeleted"in V),get:(V)=>V.contextMessageDeleted,set:(V,me)=>{V.contextMessageDeleted=me}},metadata:K},Tt,Ct),Te(this,null,Et,{kind:"accessor",name:"contextUserOfficialApplication",static:!1,private:!1,access:{has:(V)=>("contextUserOfficialApplication"in V),get:(V)=>V.contextUserOfficialApplication,set:(V,me)=>{V.contextUserOfficialApplication=me}},metadata:K},$t,Dt),Te(this,null,jt,{kind:"accessor",name:"contextUserServer",static:!1,private:!1,access:{has:(V)=>("contextUserServer"in V),get:(V)=>V.contextUserServer,set:(V,me)=>{V.contextUserServer=me}},metadata:K},St,Ht),Te(this,null,Vt,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(V)=>("compactMode"in V),get:(V)=>V.compactMode,set:(V,me)=>{V.compactMode=me}},metadata:K},ie,O),Te(this,null,le,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(V)=>("lightTheme"in V),get:(V)=>V.lightTheme,set:(V,me)=>{V.lightTheme=me}},metadata:K},gt,Lt),Te(null,i={value:e},t,{kind:"class",name:e.name,metadata:K},null,s),Rt=e=i.value,K)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:K})}static styles=[ua.styles,F`
			:host .discord-slash-command-name {
				color: color-mix(in oklab, hsl(200 calc(1 * 100%) 49.4% / 1) 100%, black 0%) !important;
				font-weight: 500;
				background-color: #3c4270;
				border-radius: 3px;
				display: flex;
				padding: 0 5px;
				align-items: center;
				gap: 2px;
				cursor: default;
			}

			:host .discord-slash-command-name:hover {
				color: #fffffd !important;
				background-color: #5865f2;
			}

			.discord-context-command-name {
				color: color-mix(in oklab, hsl(200 calc(1 * 100%) 49.4% / 1) 100%, black 0%) !important;
				opacity: 0.64;
				cursor: default;
				font-weight: 500;
			}

			.discord-arrow-right-icon {
				transform: rotate(267deg);
				width: 12px;
				height: 12px;
				fill: none;
				margin-right: 2px;
				margin-left: 2px;
				margin-top: 3px;
			}

			.discord-context-user {
				display: flex;
				align-items: center;
				margin-top: 3px;
			}

			.discord-message-margintop {
				margin-top: 3px;
			}

			:host .discord-message-deleted {
				color: rgb(185, 187, 190) !important;
				cursor: default;
			}

			:host .discord-replied-message-username {
				margin-right: 0;
			}

			:host([light-theme]) .discord-replied-message-username {
				color: rgb(46, 51, 56);
			}

			:host([compact-mode]) .discord-context-user {
				display: flex;
				align-items: center;
				margin: 0 !important;
			}

			:host([compact-mode]) .discord-message-margintop {
				margin-top: 0 !important;
			}
		`];#e=pe(this,n,void 0);get profile(){return this.#e}set profile(K){this.#e=K}#t=(pe(this,h),pe(this,m,"User"));get author(){return this.#t}set author(K){this.#t=K}#i=(pe(this,o),pe(this,_,void 0));get avatar(){return this.#i}set avatar(K){this.#i=K}#s=(pe(this,f),pe(this,c,void 0));get roleColor(){return this.#s}set roleColor(K){this.#s=K}#a=(pe(this,l),pe(this,D,void 0));get command(){return this.#a}set command(K){this.#a=K}#r=(pe(this,H),pe(this,x,"slash_command"));get type(){return this.#r}set type(K){this.#r=K}#o=(pe(this,y),pe(this,I,void 0));get contextUserProfile(){return this.#o}set contextUserProfile(K){this.#o=K}#l=(pe(this,k),pe(this,R,"User"));get contextUserName(){return this.#l}set contextUserName(K){this.#l=K}#n=(pe(this,ae),pe(this,W,void 0));get contextUserAvatar(){return this.#n}set contextUserAvatar(K){this.#n=K}#c=(pe(this,E),pe(this,ee,void 0));get contextUserRoleColor(){return this.#c}set contextUserRoleColor(K){this.#c=K}#h=(pe(this,G),pe(this,B,!1));get contextUserBot(){return this.#h}set contextUserBot(K){this.#h=K}#d=(pe(this,w),pe(this,A,!1));get contextUserBotVerified(){return this.#d}set contextUserBotVerified(K){this.#d=K}#m=(pe(this,de),pe(this,N,!1));get contextCommandReply(){return this.#m}set contextCommandReply(K){this.#m=K}#p=(pe(this,z),pe(this,re,!1));get contextAttachmentReply(){return this.#p}set contextAttachmentReply(K){this.#p=K}#f=(pe(this,U),pe(this,wt,void 0));get contextMessageReply(){return this.#f}set contextMessageReply(K){this.#f=K}#u=(pe(this,kt),pe(this,Tt,!1));get contextMessageDeleted(){return this.#u}set contextMessageDeleted(K){this.#u=K}#g=(pe(this,Ct),pe(this,$t,!1));get contextUserOfficialApplication(){return this.#g}set contextUserOfficialApplication(K){this.#g=K}#v=(pe(this,Dt),pe(this,St,!1));get contextUserServer(){return this.#v}set contextUserServer(K){this.#v=K}#_=(pe(this,Ht),pe(this,ie,!1));get compactMode(){return this.#_}set compactMode(K){this.#_=K}#b=(pe(this,O),pe(this,gt,!1));get lightTheme(){return this.#b}set lightTheme(K){this.#b=K}validCommandTypes=(pe(this,Lt),new Set(["user_command","message_command","slash_command"]));checkType(){if(this.type){if(typeof this.type!=="string")throw TypeError("DiscordCommand `type` prop must be a string.");else if(!this.validCommandTypes.has(this.type))throw RangeError("DiscordCommand `type` prop must be one of: 'uer_command', 'message_command' or 'slash_command'")}}resolveAvatar(K){return He[K]??K??He.default}render(){this.checkType();let K={author:this.author,bot:!1,verified:!1,server:!1,roleColor:this.roleColor},V=Reflect.get(it,this.profile)??{},me={...K,...V,avatar:this.resolveAvatar(V.avatar??this.avatar)},Gi={author:this.contextUserName,bot:this.contextUserBot,verified:this.contextUserBotVerified,server:!1,roleColor:this.contextUserRoleColor},vi=Reflect.get(it,this.contextUserProfile)??{},Be={...Gi,...vi,avatar:this.resolveAvatar(vi.avatar??this.contextUserAvatar)},Ji=this.contextMessageDeleted?g`<em class="discord-message-deleted">Original message was deleted</em>`:this.contextMessageReply;return g`
			${P(this.compactMode,()=>g`<div class="discord-reply-badge">${ga()}</div>`,()=>g`<img class="discord-replied-message-avatar" src="${Q(me.avatar)}" alt="${Q(me.author)}" />`)}
			<span class="discord-replied-message-username" style=${Ne({color:me.roleColor??""})}>${me.author}</span>
			<span> used </span>
			${P(this.type==="slash_command",()=>g`<div class="discord-replied-message-content discord-slash-command-name">
						${va()}<span>${this.command}</span>
					</div>`)}
			${P(this.type==="user_command",()=>g`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${di({class:"discord-arrow-right-icon"})}
						<div class="discord-context-user">
							${P(!this.compactMode,()=>g`<img
										class="discord-replied-message-avatar"
										src="${Q(Be.avatar)}"
										alt="${Q(Be.author)}"
									/>`)}
							<span class="discord-replied-message-username" style=${Ne({color:Be.roleColor??""})}
								>${Be.author}</span
							>
						</div>`)}
			${P(this.type==="message_command",()=>g`<div class="discord-replied-message-content discord-context-command-name"><span>${this.command}</span></div>
						${di({class:"discord-arrow-right-icon"})}
						${P(!this.contextMessageDeleted,()=>g`<div class="discord-context-user">
									${P(!this.compactMode,()=>P(!this.contextUserOfficialApplication,()=>g`<img
													class="discord-replied-message-avatar"
													src="${Q(Be.avatar)}"
													alt="${Q(Be.author)}"
												/>`,()=>g`<img
													class="discord-replied-message-avatar"
													src="${Q(He.blue)}"
													alt="OFFICIALAPPLICATION"
												/>`))}
									${P(Be.bot,()=>g`<span class="discord-application-tag">${Be.verified?$e():""}App</span>`,()=>P(this.contextUserServer,()=>g`<span class="discord-application-tag">SERVER</span>`,()=>P(this.contextUserOfficialApplication,()=>g`<span class="discord-application-tag">${$e()}OFFICIAL</span>`)))}
									<span class="discord-replied-message-username" style=${Ne({color:Be.roleColor??""})}
										>${Be.author}</span
									><span></span>
								</div>`,()=>P(this.contextMessageDeleted,()=>_a({class:"discord-message-margintop",style:"margin-right: 3px;"})))}
						<div class="discord-replied-message-content discord-message-margintop">${Ji}</div>
						${P(this.contextCommandReply&&!this.contextMessageDeleted,()=>Fi({class:"discord-replied-message-content-icon discord-message-margintop"}),()=>P(this.contextAttachmentReply,()=>Ui({class:"discord-replied-message-content-icon discord-message-margintop"})))} `)}
		`}static{pe(e,s)}};return Rt=e})();var mi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ot=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ql=(()=>{let t=[Z("discord-custom-emoji")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b({attribute:!1})],p=[b({type:Boolean,attribute:"embed-emoji"})],d=[b({type:Boolean,attribute:"jumbo"})],mi(this,null,u,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(y)=>("name"in y),get:(y)=>y.name,set:(y,L)=>{y.name=L}},metadata:x},n,h),mi(this,null,v,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(y)=>("url"in y),get:(y)=>y.url,set:(y,L)=>{y.url=L}},metadata:x},m,o),mi(this,null,r,{kind:"accessor",name:"customEmojisMap",static:!1,private:!1,access:{has:(y)=>("customEmojisMap"in y),get:(y)=>y.customEmojisMap,set:(y,L)=>{y.customEmojisMap=L}},metadata:x},_,f),mi(this,null,p,{kind:"accessor",name:"embedEmoji",static:!1,private:!1,access:{has:(y)=>("embedEmoji"in y),get:(y)=>y.embedEmoji,set:(y,L)=>{y.embedEmoji=L}},metadata:x},c,l),mi(this,null,d,{kind:"accessor",name:"jumbo",static:!1,private:!1,access:{has:(y)=>("jumbo"in y),get:(y)=>y.jumbo,set:(y,L)=>{y.jumbo=L}},metadata:x},D,H),mi(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		.discord-custom-emoji {
			display: inline-block;
			cursor: pointer;
		}

		.discord-custom-emoji .discord-custom-emoji-image {
			object-fit: contain;
			width: 1.375rem;
			height: 1.375rem;
			vertical-align: bottom;
		}

		.discord-custom-emoji .discord-custom-jumbo-emoji-image {
			width: 3rem;
			height: 3rem;
			min-height: 3rem;
		}

		.discord-embed-custom-emoji {
			display: inline-block;
		}

		.discord-embed-custom-emoji .discord-embed-custom-emoji-image {
			width: 18px;
			height: 18px;
			vertical-align: bottom;
		}
	`;#e=ot(this,n,void 0);get name(){return this.#e}set name(x){this.#e=x}#t=(ot(this,h),ot(this,m,void 0));get url(){return this.#t}set url(x){this.#t=x}#i=(ot(this,o),ot(this,_,{}));get customEmojisMap(){return this.#i}set customEmojisMap(x){this.#i=x}#s=(ot(this,f),ot(this,c,void 0));get embedEmoji(){return this.#s}set embedEmoji(x){this.#s=x}#a=(ot(this,l),ot(this,D,void 0));get jumbo(){return this.#a}set jumbo(x){this.#a=x}willUpdate(){if(!this.url&&Boolean(this.name)){let x=hi(this.name)??this.customEmojisMap[this.name];if(x)this.url??=x.url??"",this.embedEmoji??=x.embedEmoji??!1}}render(){let x=`:${this.name}:`;return g`<span
			class=${ue({"discord-embed-custom-emoji":this.embedEmoji,"discord-custom-emoji":!this.embedEmoji})}
			><img
				aria-label=${x}
				src=${Q(this.url)}
				alt=${x}
				draggable="false"
				class=${ue({"discord-embed-custom-emoji-image":this.embedEmoji,"discord-custom-emoji-image":!this.embedEmoji,"discord-custom-jumbo-emoji-image":this.jumbo})}
		/></span> `}constructor(){super(...arguments);ot(this,H)}static{ot(e,s)}};return J=e})();var Ye=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},xe=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Wl=(()=>{let t=[Z("discord-embed")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[];var ke=class extends a{static{e=this}static{let N=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b({attribute:"author-name"})],r=[b({attribute:"author-image"})],p=[b({attribute:"author-url"})],d=[b({attribute:"embed-title"})],J=[b({attribute:!1})],L=[b()],C=[b()],fe=[b()],oe=[b()],ne=[b()],T=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Ye(this,null,u,{kind:"accessor",name:"color",static:!1,private:!1,access:{has:(z)=>("color"in z),get:(z)=>z.color,set:(z,te)=>{z.color=te}},metadata:N},n,h),Ye(this,null,v,{kind:"accessor",name:"authorName",static:!1,private:!1,access:{has:(z)=>("authorName"in z),get:(z)=>z.authorName,set:(z,te)=>{z.authorName=te}},metadata:N},m,o),Ye(this,null,r,{kind:"accessor",name:"authorImage",static:!1,private:!1,access:{has:(z)=>("authorImage"in z),get:(z)=>z.authorImage,set:(z,te)=>{z.authorImage=te}},metadata:N},_,f),Ye(this,null,p,{kind:"accessor",name:"authorUrl",static:!1,private:!1,access:{has:(z)=>("authorUrl"in z),get:(z)=>z.authorUrl,set:(z,te)=>{z.authorUrl=te}},metadata:N},c,l),Ye(this,null,d,{kind:"accessor",name:"embedTitle",static:!1,private:!1,access:{has:(z)=>("embedTitle"in z),get:(z)=>z.embedTitle,set:(z,te)=>{z.embedTitle=te}},metadata:N},D,H),Ye(this,null,J,{kind:"accessor",name:"embedEmojisMap",static:!1,private:!1,access:{has:(z)=>("embedEmojisMap"in z),get:(z)=>z.embedEmojisMap,set:(z,te)=>{z.embedEmojisMap=te}},metadata:N},x,y),Ye(this,null,L,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(z)=>("url"in z),get:(z)=>z.url,set:(z,te)=>{z.url=te}},metadata:N},I,k),Ye(this,null,C,{kind:"accessor",name:"thumbnail",static:!1,private:!1,access:{has:(z)=>("thumbnail"in z),get:(z)=>z.thumbnail,set:(z,te)=>{z.thumbnail=te}},metadata:N},R,ae),Ye(this,null,fe,{kind:"accessor",name:"image",static:!1,private:!1,access:{has:(z)=>("image"in z),get:(z)=>z.image,set:(z,te)=>{z.image=te}},metadata:N},W,E),Ye(this,null,oe,{kind:"accessor",name:"video",static:!1,private:!1,access:{has:(z)=>("video"in z),get:(z)=>z.video,set:(z,te)=>{z.video=te}},metadata:N},ee,G),Ye(this,null,ne,{kind:"accessor",name:"provider",static:!1,private:!1,access:{has:(z)=>("provider"in z),get:(z)=>z.provider,set:(z,te)=>{z.provider=te}},metadata:N},B,w),Ye(this,null,T,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(z)=>("lightTheme"in z),get:(z)=>z.lightTheme,set:(z,te)=>{z.lightTheme=te}},metadata:N},A,de),Ye(null,i={value:e},t,{kind:"class",name:e.name,metadata:N},null,s),ke=e=i.value,N)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:N})}static styles=F`
		:host {
			color: #dcddde;
			display: flex;
			font-size: 13px;
			line-height: 150%;
			margin-bottom: 8px;
			margin-top: 8px;
		}

		:host([light-theme]) {
			color: #2e3338;
		}

		:host .discord-left-border {
			background-color: #202225;
			border-radius: 4px 0 0 4px;
			flex-shrink: 0;
			width: 4px;
		}

		:host([light-theme]) .discord-left-border {
			background-color: #e3e5e8;
		}

		:host .discord-embed-root {
			display: grid;
			grid-auto-flow: row;
			grid-row-gap: 0.25rem;
			min-height: 0;
			min-width: 0;
			text-indent: 0;
		}

		:host .discord-embed-wrapper {
			background-color: #2f3136;
			max-width: 520px;
			border: 1px solid rgba(46, 48, 54, 0.6);
			border-radius: 0 4px 4px 0;
			justify-self: start;
			align-self: start;
			display: grid;
			box-sizing: border-box;
		}

		:host([light-theme]) .discord-embed-wrapper {
			background-color: rgb(242, 243, 245);
			border-color: rgba(205, 205, 205, 0.3);
		}

		:host .discord-embed-wrapper .discord-embed-grid {
			display: inline-grid;
			grid-template-columns: auto -webkit-min-content;
			grid-template-columns: auto min-content;
			grid-template-columns: auto;
			grid-template-rows: auto;
			padding: 0.5rem 1rem 1rem 0.75rem;
		}

		:host .discord-embed-thumbnail {
			border-radius: 4px;
			flex-shrink: 0;
			grid-column: 2/2;
			grid-row: 1/8;
			justify-self: end;
			margin-left: 16px;
			margin-top: 8px;
			max-height: 80px;
			max-width: 80px;
			object-fit: contain;
			object-position: top center;
		}

		:host .discord-embed-author {
			-webkit-box-align: center;
			align-items: center;
			color: #fff;
			font-size: 14px;
			display: flex;
			font-weight: 600;
			grid-column: 1 / 1;
			margin-top: 8px;
			min-width: 0;
		}

		:host([light-theme]) .discord-embed-author {
			color: #060607;
		}

		:host .discord-embed-author a {
			color: #fff;
			font-weight: 600;
			text-decoration: none;
		}

		:host .discord-embed-author a:hover {
			text-decoration: underline;
		}

		:host([light-theme]) .discord-embed-author a {
			color: #060607;
		}

		:host .discord-embed-author .discord-author-image {
			border-radius: 50%;
			height: 24px;
			margin-right: 8px;
			width: 24px;
		}

		:host .discord-embed-author-block,
		:host .discord-embed-author-block > span {
			max-width: 95%;
		}

		:host .discord-embed-provider {
			font-size: 0.75rem;
			line-height: 1rem;
			font-weight: 400;
			grid-column: 1/1;
			margin-top: 8px;
			unicode-bidi: plaintext;
			text-align: left;
		}

		:host([light-theme]) .discord-embed-provider {
			color: #4f545c;
		}

		:host .discord-embed-title {
			-webkit-box-align: center;
			align-items: center;
			color: #fff;
			display: inline-block;
			font-size: 1rem;
			font-weight: 600;
			grid-column: 1 / 1;
			margin-top: 8px;
			min-width: 0;
		}

		:host([light-theme]) .discord-embed-title {
			color: #060607;
		}

		:host .discord-embed-title a {
			color: #00aff4;
			font-weight: 600;
			text-decoration: none;
		}

		:host .discord-embed-title a:hover {
			text-decoration: underline;
		}

		:host .discord-embed-image {
			border-radius: 4px;
			max-width: 300px;
			max-height: 300px;
		}

		:host .discord-embed-media {
			border-radius: 4px;
			contain: paint;
			display: block;
			grid-column: 1/1;
			margin-top: 16px;
		}

		:host .discord-embed-media.discord-embed-media-video {
			height: 225px;
		}

		:host .discord-embed.media .discord-embed-image {
			overflow: hidden;
			position: relative;
			user-select: text;
		}

		:host .discord-embed-media .discord-embed-video {
			-webkit-box-align: center;
			-webkit-box-pack: center;
			align-items: center;
			border-radius: 0;
			cursor: pointer;
			display: flex;
			height: 100%;
			justify-content: center;
			max-height: 100%;
			width: 100%;

			width: 400px;
			height: 225px;
			left: 0px;
			top: 0px;
		}

		.discord-embed-custom-emoji {
			display: inline-block;
		}

		.discord-embed-custom-emoji .discord-embed-custom-emoji-image {
			width: 18px;
			height: 18px;
			vertical-align: bottom;
		}

		slot[name='footer']::slotted(*) {
			grid-column: 1/3;
			grid-row: auto/auto;
		}
	`;#e=xe(this,n,void 0);get color(){return this.#e}set color(N){this.#e=N}#t=(xe(this,h),xe(this,m,void 0));get authorName(){return this.#t}set authorName(N){this.#t=N}#i=(xe(this,o),xe(this,_,void 0));get authorImage(){return this.#i}set authorImage(N){this.#i=N}#s=(xe(this,f),xe(this,c,void 0));get authorUrl(){return this.#s}set authorUrl(N){this.#s=N}#a=(xe(this,l),xe(this,D,void 0));get embedTitle(){return this.#a}set embedTitle(N){this.#a=N}#r=(xe(this,H),xe(this,x,{}));get embedEmojisMap(){return this.#r}set embedEmojisMap(N){this.#r=N}#o=(xe(this,y),xe(this,I,void 0));get url(){return this.#o}set url(N){this.#o=N}#l=(xe(this,k),xe(this,R,void 0));get thumbnail(){return this.#l}set thumbnail(N){this.#l=N}#n=(xe(this,ae),xe(this,W,void 0));get image(){return this.#n}set image(N){this.#n=N}#c=(xe(this,E),xe(this,ee,void 0));get video(){return this.#c}set video(N){this.#c=N}#h=(xe(this,G),xe(this,B,void 0));get provider(){return this.#h}set provider(N){this.#h=N}#d=(xe(this,w),xe(this,A,!1));get lightTheme(){return this.#d}set lightTheme(N){this.#d=N}render(){let N=this.parseTitle(this.authorName),z=this.parseTitle(this.embedTitle);return g`<div style=${Ne({"background-color":this.color})} class="discord-left-border"></div>
			<div class="discord-embed-root">
				<div class="discord-embed-wrapper">
					<div class="discord-embed-grid">
						${P(this.provider,()=>g`<div class="discord-embed-provider">${this.provider}</div>`)}
						${P(N,()=>g`<div class="discord-embed-author">
									${P(this.authorImage,()=>g`<img src=${Q(this.authorImage)} alt="" class="discord-author-image" />`)}
									${P(this.authorUrl,()=>g`<a
												href=${Q(this.authorUrl)}
												target="_blank"
												rel="noopener noreferrer"
												class="discord-embed-author-block"
											>
												<span class="discord-embed-author-block">${N}</span>
											</a>`,()=>g`<span class="discord-embed-author-block">${N}</span>`)}
								</div>`)}
						${P(z,()=>g`<div class="discord-embed-title">
									${this.url?g`<a href="${this.url}" target="_blank" rel="noopener noreferrer"> ${z} </a>`:g`${z}`}
								</div>`)}
						<slot name="description"></slot>
						<slot name="fields"></slot>
						${P(this.image||this.video,()=>g`<div class=${ue({"discord-embed-media":!0,"discord-embed-media-video":Boolean(this.video)})}>
									${this.renderMedia()}
								</div>`)}
						${P(this.thumbnail,()=>g`<img src=${Q(this.thumbnail)} alt="" class="discord-embed-thumbnail" />`)}
						<slot name="footer"></slot>
					</div>
				</div>
			</div>`}renderMedia(){if(this.video)return g`
				<video
					controls
					muted
					preload="none"
					poster=${Q(this.image)}
					src=${Q(this.video)}
					height="225"
					width="400"
					class="discord-embed-video"
				>
					<img src=${Q(this.image)} alt="Discord embed media" class="discord-embed-image" />
				</video>
			`;if(this.image)return g`<img src=${Q(this.image)} alt="Discord embed media" class="discord-embed-image" />`;return null}parseTitle(N){if(!N)return null;let z=[],te="";for(let re of N.split(`
`)){for(let U of re.split(" ")){let ge=hi(U)??this.embedEmojisMap[U]??{};if(ge.name)z.push(g`<discord-custom-emoji name=${ge.name} url=${Q(ge.url)} embed-emoji></discord-custom-emoji>`);else te+=`${U} `;if(te===" ")z.push(g`<br />`)}z.push(te),te=""}return z.map((re)=>{if(typeof re==="string")return g`<span>${re}</span>`;return re})}constructor(){super(...arguments);xe(this,de)}static{xe(e,s)}};return ke=e})();var Zl=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Yl=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Ql=(()=>{let t=[Z("discord-embed-description")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Zl(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			font-size: 0.875rem;
			font-weight: 400;
			grid-column: 1/1;
			line-height: 1.125rem;
			margin-top: 8px;
			min-width: 0;
		}
	`;render(){return g`<slot></slot>`}static{Yl(e,s)}};return u=e})();var pi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},lt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Gl=(()=>{let t=[Z("discord-embed-field")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({reflect:!0,attribute:"field-title"})],v=[b({attribute:!1})],r=[b({type:Boolean,reflect:!0,attribute:"inline"})],p=[b({type:Number,reflect:!0,attribute:"inline-index"})],d=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],pi(this,null,u,{kind:"accessor",name:"fieldTitle",static:!1,private:!1,access:{has:(y)=>("fieldTitle"in y),get:(y)=>y.fieldTitle,set:(y,L)=>{y.fieldTitle=L}},metadata:x},n,h),pi(this,null,v,{kind:"accessor",name:"embedFieldEmojisMap",static:!1,private:!1,access:{has:(y)=>("embedFieldEmojisMap"in y),get:(y)=>y.embedFieldEmojisMap,set:(y,L)=>{y.embedFieldEmojisMap=L}},metadata:x},m,o),pi(this,null,r,{kind:"accessor",name:"inline",static:!1,private:!1,access:{has:(y)=>("inline"in y),get:(y)=>y.inline,set:(y,L)=>{y.inline=L}},metadata:x},_,f),pi(this,null,p,{kind:"accessor",name:"inlineIndex",static:!1,private:!1,access:{has:(y)=>("inlineIndex"in y),get:(y)=>y.inlineIndex,set:(y,L)=>{y.inlineIndex=L}},metadata:x},c,l),pi(this,null,d,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,L)=>{y.lightTheme=L}},metadata:x},D,H),pi(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		:host {
			font-size: 0.875rem;
			line-height: 1.125rem;
			min-width: 0;
			font-weight: 400;
			grid-column: 1/13;
			word-break: break-word;
		}

		:host .discord-field-title {
			color: #ffffff;
			font-weight: 600;
			font-size: 0.875rem;
			line-height: 1.125rem;
			min-width: 0;
			margin-bottom: 2px;
		}

		:host .discord-inline-field {
			flex-grow: 1;
			flex-basis: auto;
			min-width: 150px;
		}

		:host([light-theme]) .discord-field-title {
			color: #313338;
		}
	`;#e=lt(this,n,void 0);get fieldTitle(){return this.#e}set fieldTitle(x){this.#e=x}#t=(lt(this,h),lt(this,m,{}));get embedFieldEmojisMap(){return this.#t}set embedFieldEmojisMap(x){this.#t=x}#i=(lt(this,o),lt(this,_,!1));get inline(){return this.#i}set inline(x){this.#i=x}#s=(lt(this,f),lt(this,c,void 0));get inlineIndex(){return this.#s}set inlineIndex(x){this.#s=x}#a=(lt(this,l),lt(this,D,!1));get lightTheme(){return this.#a}set lightTheme(x){this.#a=x}validInlineIndices=(lt(this,H),new Set([1,2,3]));checkInlineIndex(){if(this.inlineIndex){let x=Number(this.inlineIndex);if(!Number.isNaN(x)&&!this.validInlineIndices.has(x))throw RangeError("DiscordEmbedField `inlineIndex` prop must be one of: 1, 2, or 3")}}render(){this.checkInlineIndex();let x=this.parseTitle(this.fieldTitle),y=P(x,()=>g`<div class="discord-field-title">${[...x]}</div>`);return g`${y}<slot></slot>`}parseTitle(x){if(!x)return null;let y=[],L="";for(let I of x.split(`
`)){for(let k of I.split(" ")){let C=hi(k)??this.embedFieldEmojisMap[k]??{};if(C.name)y.push(g`<discord-custom-emoji name=${C.name} url=${Q(C.url)} embed-emoji></discord-custom-emoji>`);else L+=`${k} `;if(L===" ")y.push(g`<br />`)}y.push(L),L=""}return y.map((I)=>{if(typeof I==="string")return g`<span>${I}</span>`;return I})}static{lt(e,s)}};return J=e})();var Jl=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Xl=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Kl=(()=>{let t=[Z("discord-embed-fields")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(Jl(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			display: grid;
			grid-column: 1/1;
			margin-top: 8px;
			grid-gap: 8px;
		}

		::slotted([inline-index='1']) {
			grid-column: 1/5 !important;
		}

		::slotted([inline-index='2']) {
			grid-column: 5/9 !important;
		}

		::slotted([inline-index='3']) {
			grid-column: 9/13 !important;
		}
	`;render(){return g`<slot></slot>`}static{Xl(e,s)}};return u=e})();var qi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},bt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},en=(()=>{let t=[Z("discord-embed-footer")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[];var d=class extends a{static{e=this}static{let D=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({attribute:"footer-image"})],v=[b({attribute:"footer-image-alt"})],r=[b({type:String,reflect:!0,converter:(H)=>Nt(H),attribute:!0})],p=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],qi(this,null,u,{kind:"accessor",name:"footerImage",static:!1,private:!1,access:{has:(H)=>("footerImage"in H),get:(H)=>H.footerImage,set:(H,J)=>{H.footerImage=J}},metadata:D},n,h),qi(this,null,v,{kind:"accessor",name:"footerImageAlt",static:!1,private:!1,access:{has:(H)=>("footerImageAlt"in H),get:(H)=>H.footerImageAlt,set:(H,J)=>{H.footerImageAlt=J}},metadata:D},m,o),qi(this,null,r,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(H)=>("timestamp"in H),get:(H)=>H.timestamp,set:(H,J)=>{H.timestamp=J}},metadata:D},_,f),qi(this,null,p,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(H)=>("lightTheme"in H),get:(H)=>H.lightTheme,set:(H,J)=>{H.lightTheme=J}},metadata:D},c,l),qi(null,i={value:e},t,{kind:"class",name:e.name,metadata:D},null,s),d=e=i.value,D)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:D})}static styles=F`
		:host {
			-webkit-box-align: center;
			align-items: center;
			display: flex;
			font-size: 12px;
			line-height: 16px;
			font-weight: 500;
			margin-top: 8px;
		}

		:host([light-theme]) {
			color: #747f8d;
		}

		:host .discord-footer-image {
			border-radius: 50%;
			flex-shrink: 0;
			height: 20px;
			margin-right: 8px;
			width: 20px;
		}

		:host .discord-footer-separator {
			color: #dcddde;
			font-weight: 500;
			display: inline-block;
			margin: 0 4px;
		}

		:host([light-theme]) .discord-footer-separator {
			color: #5c5e66;
		}
	`;#e=bt(this,n,void 0);get footerImage(){return this.#e}set footerImage(D){this.#e=D}#t=(bt(this,h),bt(this,m,void 0));get footerImageAlt(){return this.#t}set footerImageAlt(D){this.#t=D}#i=(bt(this,o),bt(this,_,void 0));get timestamp(){return this.#i}set timestamp(D){this.#i=D}#s=(bt(this,f),bt(this,c,!1));get lightTheme(){return this.#s}set lightTheme(D){this.#s=D}updateTimestamp(D){if(D&&!Number.isNaN(new Date(D).getTime()))this.timestamp=Nt(D)}render(){return this.updateTimestamp(this.timestamp),g`${P(this.footerImage,()=>g`<img src=${Q(this.footerImage)} alt=${Q(this.footerImageAlt)} class="discord-footer-image" />`)}
			<slot></slot>
			${P(this.timestamp,()=>g`<span class="discord-footer-separator">&bull;</span>`)}
			${P(this.timestamp,()=>` ${this.timestamp}`,()=>null)}`}constructor(){super(...arguments);bt(this,l)}static{bt(e,s)}};return d=e})();var tn=j`
	<path
	fill="#939bf9"
	d="m72 29.3v60.3c0 2.24 0 3.36-.44 4.22-.38.74-1 1.36-1.74 1.74-.86.44-1.98.44-4.22.44h-59.2c-2.24 0-3.36 0-4.22-.44-.74-.38-1.36-1-1.74-1.74-.44-.86-.44-1.98-.44-4.22v-83.2c0-2.24 0-3.36.44-4.22.38-.74 1-1.36 1.74-1.74.86-.44 1.98-.44 4.22-.44h36.3c1.96 0 2.94 0 3.86.22.5.12.98.28 1.44.5v16.88c0 2.24 0 3.36.44 4.22.38.74 1 1.36 1.74 1.74.86.44 1.98.44 4.22.44h16.88c.22.46.38.94.5 1.44.22.92.22 1.9.22 3.86z" fill="#d3d6fd"/><path d="m68.26 20.26c1.38 1.38 2.06 2.06 2.56 2.88.18.28.32.56.46.86h-16.88c-2.24 0-3.36 0-4.22-.44-.74-.38-1.36-1-1.74-1.74-.44-.86-.44-1.98-.44-4.22v-16.880029c.3.14.58.28.86.459999.82.5 1.5 1.18 2.88 2.56z" />
`;function ba(t={}){return g`<svg ${S(t)} aria-hidden="false" fill="none" width="72" height="96" viewBox="0 0 72 96">${tn}</svg>`}var yt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Le=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},sn=(()=>{let t=[Z("discord-file-attachment")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[];var fe=class extends a{static{e=this}static{let W=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b({type:Number})],r=[b({attribute:"bytes-unit"})],p=[b()],d=[b()],J=[b()],L=[b()],C=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],yt(this,null,u,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(E)=>("name"in E),get:(E)=>E.name,set:(E,oe)=>{E.name=oe}},metadata:W},n,h),yt(this,null,v,{kind:"accessor",name:"bytes",static:!1,private:!1,access:{has:(E)=>("bytes"in E),get:(E)=>E.bytes,set:(E,oe)=>{E.bytes=oe}},metadata:W},m,o),yt(this,null,r,{kind:"accessor",name:"bytesUnit",static:!1,private:!1,access:{has:(E)=>("bytesUnit"in E),get:(E)=>E.bytesUnit,set:(E,oe)=>{E.bytesUnit=oe}},metadata:W},_,f),yt(this,null,p,{kind:"accessor",name:"href",static:!1,private:!1,access:{has:(E)=>("href"in E),get:(E)=>E.href,set:(E,oe)=>{E.href=oe}},metadata:W},c,l),yt(this,null,d,{kind:"accessor",name:"rel",static:!1,private:!1,access:{has:(E)=>("rel"in E),get:(E)=>E.rel,set:(E,oe)=>{E.rel=oe}},metadata:W},D,H),yt(this,null,J,{kind:"accessor",name:"target",static:!1,private:!1,access:{has:(E)=>("target"in E),get:(E)=>E.target,set:(E,oe)=>{E.target=oe}},metadata:W},x,y),yt(this,null,L,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(E)=>("type"in E),get:(E)=>E.type,set:(E,oe)=>{E.type=oe}},metadata:W},I,k),yt(this,null,C,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(E)=>("lightTheme"in E),get:(E)=>E.lightTheme,set:(E,oe)=>{E.lightTheme=oe}},metadata:W},R,ae),yt(null,i={value:e},t,{kind:"class",name:e.name,metadata:W},null,s),fe=e=i.value,W)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:W})}static styles=F`
		:host {
			display: grid;
			height: -moz-fit-content;
			height: fit-content;
			grid-auto-flow: row;
			grid-row-gap: 0.25rem;
			grid-template-columns: repeat(auto-fill, minmax(100%, 1fr));
			text-indent: 0;
			min-height: 0;
			min-width: 0;
			padding-top: 0.125rem;
			padding-bottom: 0.125rem;
			position: relative;
		}

		:host > * {
			justify-self: start;
			align-self: start;
		}

		.discord-file-attachment-non-visual-media-item-container:hover .discord-button-download-attachment {
			display: block !important;
		}

		.discord-button-download-attachment {
			display: none;
			position: absolute;
			top: -8px;
			right: -8px;
			border-radius: 5px;
			outline: color-mix(in oklab, hsl(220 calc(1 * 6.5%) 18% / 1) 100%, black 0%);
			background-color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
		}

		.discord-link-download-attachment {
			color: color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%);
			display: flex;
		}

		.discord-icon-download {
			padding: 6px;
		}

		.discord-file-attachment-non-visual-media-item-container {
			margin-top: 8px;
			max-width: 100%;
			display: flex;
			flex-direction: column;
			position: relative;
		}

		.discord-file-attachment-non-visual-media-item {
			width: -moz-fit-content;
			width: fit-content;
			max-width: 100%;
		}

		.discord-file-attachment-mosaic-item-media {
			position: relative;
			max-height: inherit;
			border-radius: 2px;
			width: 100%;
			align-items: center;
			display: flex;
			flex-flow: row nowrap;
			max-width: 100%;
			height: 100%;
		}

		.discord-file-attachment-mosaic-style {
			padding: 16px;
			border-radius: 8px;
			width: 432px;
			max-width: 100%;
			flex: auto;
			border-color: #202020;
			background-color: #282828;

			align-items: center;
			flex-direction: row;
			display: flex;
			box-sizing: border-box;
			letter-spacing: 0;
			border: 1px solid transparent;
		}

		.discord-file-attachment-light-theme.discord-file-attachment-mosaic-style {
			border-color: #f3f3f3;
			background-color: #f9f9f9;
		}

		.discord-file-attachment-icon {
			width: 30px;
			height: 40px;
			margin-right: 8px;
			flex-shrink: 0;
		}

		.discord-file-attachment-inner {
			flex: 1;
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
		}

		.discord-file-attachment-filename-link-wrapper {
			color: #00aff4;
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
		}

		.discord-file-attachment-metadata {
			line-height: 16px;
			font-size: 12px;
			font-weight: 400;
			color: hsl(223 calc(1 * 5.8%) 52.9% / 1);
			margin-right: 8px;
		}
	`;#e=Le(this,n,void 0);get name(){return this.#e}set name(W){this.#e=W}#t=(Le(this,h),Le(this,m,void 0));get bytes(){return this.#t}set bytes(W){this.#t=W}#i=(Le(this,o),Le(this,_,void 0));get bytesUnit(){return this.#i}set bytesUnit(W){this.#i=W}#s=(Le(this,f),Le(this,c,void 0));get href(){return this.#s}set href(W){this.#s=W}#a=(Le(this,l),Le(this,D,void 0));get rel(){return this.#a}set rel(W){this.#a=W}#r=(Le(this,H),Le(this,x,void 0));get target(){return this.#r}set target(W){this.#r=W}#o=(Le(this,y),Le(this,I,void 0));get type(){return this.#o}set type(W){this.#o=W}#l=(Le(this,k),Le(this,R,!1));get lightTheme(){return this.#l}set lightTheme(W){this.#l=W}render(){return g`<div class="discord-file-attachment-non-visual-media-item-container">
			<div class="discord-file-attachment-non-visual-media-item">
				<div class="discord-file-attachment-mosaic-item-media">
					<div class=${ue({"discord-file-attachment-mosaic-style":!0,"discord-file-attachment-light-theme":this.lightTheme})}>
						${ba({class:"discord-file-attachment-icon",alt:"Attachment file type: unknown",title:"unknown"})}
						<div class="discord-file-attachment-inner">
							<div class="discord-file-attachment-filename-link-wrapper">
								<discord-link
									href=${Q(this.href)}
									rel=${Q(this.rel)}
									target=${Q(this.target)}
									type=${Q(this.type)}
								>
									${this.name}
								</discord-link>
							</div>
							<div class="discord-file-attachment-metadata">
								${this.bytes}${P(this.bytesUnit,()=>g` ${this.bytesUnit}`,()=>null)}
							</div>
						</div>
					</div>
				</div>
			</div>
			<div class="discord-button-download-attachment">
				<a
					class="discord-link-download-attachment"
					aria-label="Download"
					href="${Q(this.href)}"
					rel="noreferrer noopener"
					target="_blank"
					role="button"
					tabindex="0"
				>
					${Qt()}
				</a>
			</div>
		</div>`}constructor(){super(...arguments);Le(this,ae)}static{Le(e,s)}};return fe=e})();var fi=(t,i,s)=>{for(let e of i)if(e[0]===t){let u=e[1];return u()}return s?.()};var Ur=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ya=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},an=(()=>{let t=[Z("discord-header")],i,s=[],e,a=q,u,n=[],h=[];var v=class extends a{static{e=this}static{let m=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Number,reflect:!0})],Ur(this,null,u,{kind:"accessor",name:"level",static:!1,private:!1,access:{has:(o)=>("level"in o),get:(o)=>o.level,set:(o,r)=>{o.level=r}},metadata:m},n,h),Ur(null,i={value:e},t,{kind:"class",name:e.name,metadata:m},null,s),v=e=i.value,m)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:m})}static styles=F`
		:host > * {
			margin: 16px 0 8px;
			font-weight: 700;
			line-height: 1.375em;
		}

		:host([level='1']) > h1 {
			font-size: 1.5rem;
		}

		:host([level='2']) > h2 {
			font-size: 1.25rem;
		}

		:host([level='3']) > h3 {
			font-size: 1rem;
		}

		:host([level='1']):first-child() > h1,
		:host([level='2']):first-child() > h2 {
			margin-top: 8px;
		}

		:host([level='3']):first-child() > h3 {
			margin-top: 4px;
		}
	`;#e=ya(this,n,1);get level(){return this.#e}set level(m){this.#e=m}ensureLevelIsNumber(){if(this.level&&!Number.isNaN(this.level))this.level=Number(this.level)}checkLevel(){if(this.level<1||this.level>3)throw RangeError("The level property must be a number between 1 and 3 (inclusive)")}render(){return this.ensureLevelIsNumber(),this.checkLevel(),fi(this.level,[[1,()=>g`<h1><slot></slot></h1>`],[2,()=>g`<h2><slot></slot></h2>`],[3,()=>g`<h3><slot></slot></h3>`]],()=>g`<slot></slot>`)}constructor(){super(...arguments);ya(this,h)}static{ya(e,s)}};return v=e})();var ui=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},nt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},rn=(()=>{let t=[Z("discord-image-attachment")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({reflect:!0,attribute:"url"})],v=[b({type:Number,reflect:!0,attribute:"height"})],r=[b({type:Number,reflect:!0,attribute:"width"})],p=[b({reflect:!0,attribute:"alt"})],d=[b({type:Boolean,attribute:"custom-image-element"})],ui(this,null,u,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(y)=>("url"in y),get:(y)=>y.url,set:(y,L)=>{y.url=L}},metadata:x},n,h),ui(this,null,v,{kind:"accessor",name:"height",static:!1,private:!1,access:{has:(y)=>("height"in y),get:(y)=>y.height,set:(y,L)=>{y.height=L}},metadata:x},m,o),ui(this,null,r,{kind:"accessor",name:"width",static:!1,private:!1,access:{has:(y)=>("width"in y),get:(y)=>y.width,set:(y,L)=>{y.width=L}},metadata:x},_,f),ui(this,null,p,{kind:"accessor",name:"alt",static:!1,private:!1,access:{has:(y)=>("alt"in y),get:(y)=>y.alt,set:(y,L)=>{y.alt=L}},metadata:x},c,l),ui(this,null,d,{kind:"accessor",name:"customImageElement",static:!1,private:!1,access:{has:(y)=>("customImageElement"in y),get:(y)=>y.customImageElement,set:(y,L)=>{y.customImageElement=L}},metadata:x},D,H),ui(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		:host {
			display: block;
			position: relative;
			-webkit-user-select: text;
			-moz-user-select: text;
			-ms-user-select: text;
			user-select: text;
			overflow: hidden;
			border-radius: 3px;
		}

		.discord-image-attachment {
			color: #dcddde;
			display: flex;
			font-size: 13px;
			line-height: 150%;
			margin-bottom: 8px;
			margin-top: 8px;
		}
	`;#e=nt(this,n,void 0);get url(){return this.#e}set url(x){this.#e=x}#t=(nt(this,h),nt(this,m,void 0));get height(){return this.#t}set height(x){this.#t=x}#i=(nt(this,o),nt(this,_,void 0));get width(){return this.#i}set width(x){this.#i=x}#s=(nt(this,f),nt(this,c,"discord image attachment"));get alt(){return this.#s}set alt(x){this.#s=x}#a=(nt(this,l),nt(this,D,!1));get customImageElement(){return this.#a}set customImageElement(x){this.#a=x}componentWillRender(){if(!this.customImageElement)Br(this.url)}render(){return g`
			<div class="discord-image-attachment">
				<div class="discord-image-wrapper" style="${Ne({height:`${this.height}px`,width:`${this.width}px`})}">
					${P(this.customImageElement,()=>g`<slot></slot>`,()=>g`<img
								alt=${Q(this.alt)}
								src=${Q(this.url)}
								height=${Q(this.height)}
								width=${Q(this.width)}
							/>`)}
				</div>
			</div>
		`}constructor(){super(...arguments);nt(this,H)}static{nt(e,s)}};return J=e})();var Qe=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ze=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Ls=(()=>{let t=[Z("discord-input-text")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[];var ke=class extends a{static{e=this}static{let N=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({reflect:!0,attribute:"type",type:String})],v=[b({reflect:!0,attribute:"required",type:Boolean})],r=[b({reflect:!0,attribute:"label",type:String})],p=[b({reflect:!0,attribute:"placeholder",type:String})],d=[b({reflect:!0,attribute:"min-length",type:Number})],J=[b({reflect:!0,attribute:"max-length",type:Number})],L=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],C=[b({type:String,reflect:!0,attribute:"default-value"})],fe=[Se()],oe=[Se()],ne=[Se()],T=[Se()],Qe(this,null,u,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(z)=>("type"in z),get:(z)=>z.type,set:(z,te)=>{z.type=te}},metadata:N},n,h),Qe(this,null,v,{kind:"accessor",name:"required",static:!1,private:!1,access:{has:(z)=>("required"in z),get:(z)=>z.required,set:(z,te)=>{z.required=te}},metadata:N},m,o),Qe(this,null,r,{kind:"accessor",name:"label",static:!1,private:!1,access:{has:(z)=>("label"in z),get:(z)=>z.label,set:(z,te)=>{z.label=te}},metadata:N},_,f),Qe(this,null,p,{kind:"accessor",name:"placeholder",static:!1,private:!1,access:{has:(z)=>("placeholder"in z),get:(z)=>z.placeholder,set:(z,te)=>{z.placeholder=te}},metadata:N},c,l),Qe(this,null,d,{kind:"accessor",name:"minLength",static:!1,private:!1,access:{has:(z)=>("minLength"in z),get:(z)=>z.minLength,set:(z,te)=>{z.minLength=te}},metadata:N},D,H),Qe(this,null,J,{kind:"accessor",name:"maxLength",static:!1,private:!1,access:{has:(z)=>("maxLength"in z),get:(z)=>z.maxLength,set:(z,te)=>{z.maxLength=te}},metadata:N},x,y),Qe(this,null,L,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(z)=>("lightTheme"in z),get:(z)=>z.lightTheme,set:(z,te)=>{z.lightTheme=te}},metadata:N},I,k),Qe(this,null,C,{kind:"accessor",name:"defaultValue",static:!1,private:!1,access:{has:(z)=>("defaultValue"in z),get:(z)=>z.defaultValue,set:(z,te)=>{z.defaultValue=te}},metadata:N},R,ae),Qe(this,null,fe,{kind:"accessor",name:"value",static:!1,private:!1,access:{has:(z)=>("value"in z),get:(z)=>z.value,set:(z,te)=>{z.value=te}},metadata:N},W,E),Qe(this,null,oe,{kind:"accessor",name:"hasWarning",static:!1,private:!1,access:{has:(z)=>("hasWarning"in z),get:(z)=>z.hasWarning,set:(z,te)=>{z.hasWarning=te}},metadata:N},ee,G),Qe(this,null,ne,{kind:"accessor",name:"calculatedMaxLength",static:!1,private:!1,access:{has:(z)=>("calculatedMaxLength"in z),get:(z)=>z.calculatedMaxLength,set:(z,te)=>{z.calculatedMaxLength=te}},metadata:N},B,w),Qe(this,null,T,{kind:"accessor",name:"calculatedCharactersCount",static:!1,private:!1,access:{has:(z)=>("calculatedCharactersCount"in z),get:(z)=>z.calculatedCharactersCount,set:(z,te)=>{z.calculatedCharactersCount=te}},metadata:N},A,de),Qe(null,i={value:e},t,{kind:"class",name:e.name,metadata:N},null,s),ke=e=i.value,N)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:N})}static styles=F`
		.discord-input-text {
			width: 100%;
			margin-bottom: 1em;
		}

		.discord-label-input-text {
			margin-bottom: 8px;
			font-size: 12px;
			line-height: 1.3333333333333333;
			font-weight: 700;
			text-transform: uppercase;
			letter-spacing: 0.02em;
			color: color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%);
		}

		.discord-text-input-warning-length {
			display: flex;
			align-items: center;
			font-size: 12px;
			line-height: 1.3333333333333333;
			font-weight: 700;
			text-transform: normal !important;
			letter-spacing: 0.02em;
			color: #b0b5bc;
			gap: 3px;
		}

		.discord-text-input-warning-error-text {
			font-size: 12px;
			font-weight: 500;
			font-style: italic;
			text-transform: none;
		}

		.discord-text-input-warning-bottom-error-text {
			font-size: 12px;
			line-height: 1.3333333333333333;
			font-weight: 400;
		}

		.discord-text-input-required {
			padding-left: 4px;
			color: hsl(359 calc(1 * 87.3%) 59.8% / 1);
		}

		.discord-text-input-container {
			width: 100%;
			display: flex;
			flex-direction: column;
			position: relative;
		}

		.discord-text-input-paragraph {
			width: 100%;
			resize: none;
			box-sizing: border-box;
			height: 83px;
			padding: 8px 38.92px 8px 8px;
			border-radius: 3px;
			border: medium;
			background-color: #1e1f22;
			color: #b0b5bc;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
		}

		.discord-text-input-short {
			width: 100%;
			resize: none;
			box-sizing: border-box;
			height: 40px;
			padding: 8px 38.92px 8px 8px;
			border-radius: 3px;
			border: medium;
			background-color: #1e1f22;
			color: #b0b5bc;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
		}

		input,
		textarea,
		::placeholder {
			font-weight: 400;
			font-size: 16px;
			color: #b0b5bc;
			opacity: 0.8;
		}

		.discord-text-input-paragraph::-webkit-scrollbar {
			width: 8px;
			margin-right: 5px;
			background-color: transparent;
		}

		.discord-text-input-paragraph::-webkit-scrollbar-track {
			background-color: rgba(255, 255, 255, 0.2);
			margin-right: 1em auto;
			border-radius: 10px;
		}

		.discord-text-input-paragraph::-webkit-scrollbar-thumb {
			border-radius: 10px;
			background-color: rgba(0, 0, 0, 0.5);
			margin-right: 1em auto;
		}

		.discord-text-input-textarea-max-length {
			font-size: small;
			position: absolute;
			display: flex;
			color: #b0b5bc;
			right: 0;
			bottom: 0;
			padding-right: 16px;
		}

		:host .discord-text-input-warning-length * {
			color: color-mix(in oklab, hsl(358 calc(1 * 92.9%) 72.4% / 1) 100%, black 0%) !important;
		}

		:host([light-theme]) .discord-text-input-warning-length * {
			color: color-mix(in oklab, hsl(360 calc(1 * 60.2%) 39.4% / 1) 100%, black 0%) !important;
		}

		:host([light-theme]) .discord-text-input-short,
		:host([light-theme]) .discord-label-input-text {
			color: color-mix(in oklab, hsl(228 calc(1 * 6%) 32.5% / 1) 100%, black 0%);
		}

		:host([light-theme]) .discord-text-input-paragraph,
		:host([light-theme]) .discord-text-input-short {
			background-color: rgb(253, 253, 253);
			border: 1px solid #b0b5bc;
		}

		:host([light-theme]) input,
		:host([light-theme]) textarea,
		:host([light-theme]) ::placeholder {
			font-weight: 400;
			font-size: 16px;
			color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
			opacity: 0.8;
		}

		.discord-text-input-message-needed-input,
		.discord-text-input-message-needed-min-length {
			background-color: white;
			position: absolute;
			align-items: center;
			gap: 5px;
			left: 50%;
			transform: translateX(-50%);
			opacity: 0;
			display: none;
			transition: 0.5s;
			color: black;
			border-radius: 5px;
			text-align: center;
			font-family: system-ui;
			pointer-events: none;
			padding: 10px;
			min-width: 50%;
			border: black solid 1px;
			z-index: 25;
		}

		.discord-text-input-message-needed-input::after,
		.discord-text-input-message-needed-min-length::after {
			content: '';
			position: absolute;
			bottom: 100%; /* Positions the arrow above the div */
			left: 0;
			transform: translateX(50%);
			border-width: 10px !important; /* Arrow size */
			border-style: solid !important;
			border-color: transparent transparent white transparent !important; /* Arrow pointing up */
		}

		:host([light-theme]) .discord-text-input-message-needed-input::after,
		:host([light-theme]) .discord-text-input-message-needed-min-length::after {
			border-color: transparent transparent #bfbfbf transparent !important; /* Arrow pointing up */
		}

		.discord-text-input-message-needed-min-length::after {
			transform: translate(500%);
		}

		.discord-text-input-message-needed-min-length {
			left: 50% !important;
			width: max-content;
		}

		.icon {
			width: 25px;
			height: 25px;
			background-color: darkorange;
			border-radius: 5px;
			position: relative;
			display: flex;
			justify-content: center;
			align-items: center;
			color: white;
			font-weight: bold;
			font-size: 18px;
			line-height: 1;
			text-align: center;
		}

		.exclamation {
			display: flex;
			flex-direction: column;
			align-items: center;
			line-height: 1;
		}
	`;#e=ze(this,n,"paragraph");get type(){return this.#e}set type(N){this.#e=N}#t=(ze(this,h),ze(this,m,!1));get required(){return this.#t}set required(N){this.#t=N}#i=(ze(this,o),ze(this,_,void 0));get label(){return this.#i}set label(N){this.#i=N}#s=(ze(this,f),ze(this,c,void 0));get placeholder(){return this.#s}set placeholder(N){this.#s=N}#a=(ze(this,l),ze(this,D,0));get minLength(){return this.#a}set minLength(N){this.#a=N}#r=(ze(this,H),ze(this,x,4000));get maxLength(){return this.#r}set maxLength(N){this.#r=N}#o=(ze(this,y),ze(this,I,!1));get lightTheme(){return this.#o}set lightTheme(N){this.#o=N}#l=(ze(this,k),ze(this,R,""));get defaultValue(){return this.#l}set defaultValue(N){this.#l=N}#n=(ze(this,ae),ze(this,W,""));get value(){return this.#n}set value(N){this.#n=N}#c=(ze(this,E),ze(this,ee,!1));get hasWarning(){return this.#c}set hasWarning(N){this.#c=N}#h=(ze(this,G),ze(this,B,null));get calculatedMaxLength(){return this.#h}set calculatedMaxLength(N){this.#h=N}#d=(ze(this,w),ze(this,A,0));get calculatedCharactersCount(){return this.#d}set calculatedCharactersCount(N){this.#d=N}connectedCallback(){if(super.connectedCallback(),this.defaultValue)this.value=this.defaultValue,this.calculatedCharactersCount=this.value.length}resetState(){if(this.hasWarning=!1,this.calculatedMaxLength=null,this.calculatedCharactersCount=0,this.defaultValue)this.value=this.defaultValue;else this.value=""}render(){return this.checkNeededArgument(),this.checkType(),g`
			<div class="discord-input-text">
				<div class=${ue({"discord-text-input-warning-length":this.hasWarning})}>
					<h2 class="discord-label-input-text">
						${this.label.slice(0,45)}${P(this.required&&!this.hasWarning,()=>g`<span class="discord-text-input-required">*</span>`)}
					</h2>
					${P(this.hasWarning,()=>g`<span class="discord-text-input-warning-length discord-text-input-warning-error-text">
								- Must be between ${this.minLength} and ${this.maxLength} in length.</span
							>`)}
				</div>
				<div class="discord-text-input-container">
					${P(this.type==="paragraph",()=>g`
							<div class="discord-text-input-container">
								<textarea
									@input=${(N)=>this.handleInputChange(N)}
									.required=${this.required}
									.value=${this.value}
									class="discord-text-input-paragraph"
									type="text"
									minlength="${this.minLength}"
									maxlength="${this.maxLength}"
									placeholder="${Q(this.placeholder)}"
									rows="3"
								></textarea>
								<div class="discord-text-input-textarea-max-length">
									<span
										>${P(this.valueIsNotNullOrUndefined(this.calculatedMaxLength),()=>this.calculatedMaxLength,()=>P(this.value,()=>this.maxLength-this.value.length,()=>this.maxLength))}</span
									>
								</div>
							</div>
						`)}
					${P(this.type==="short",()=>g`<input
								@input=${(N)=>this.handleInputChange(N)}
								.required=${this.required}
								.value=${this.value}
								class="discord-text-input-short"
								type="text"
								minlength="${this.minLength}"
								maxlength="${this.maxLength}"
								placeholder="${Q(this.placeholder)}"
								rows="3"
							/>`)}
				</div>
				${P(this.required,()=>g`
						<div class="discord-text-input-message-needed-input">
							<div class="icon">
								<div class="exclamation">!</div>
							</div>
							<span>Please fill out this field.</span>
						</div>
					`)}
				${P(this.valueIsNotNullOrUndefined(this.minLength),()=>g`
						<div class="discord-text-input-message-needed-min-length">
							<div class="icon">
								<div class="exclamation">!</div>
							</div>
							<span
								>Increase this text to ${this.minLength} characters or more. You are currently using ${this.calculatedCharactersCount}
								characters</span
							>
						</div>
					`)}
				<div class=${ue({"discord-text-input-warning-length":this.hasWarning})}>
					<h2 class="discord-text-input-warning-length">
						${P(this.hasWarning&&this.valueIsNotNullOrUndefined(this.minLength),()=>g`<span class="discord-text-input-warning-bottom-error-text"
									>Must be ${this.minLength} characters or more in length.</span
								>`)}
					</h2>
				</div>
			</div>
		`}validInputTextTypes=(ze(this,de),new Set(["short","paragraph"]));checkNeededArgument(){if(!this.label)throw new Ve("Label is required to input text");else if(!this.type)throw new Ve("Type is required to input text")}checkType(){if(typeof this.type!=="string")throw TypeError("DiscordInputText `type` prop must be a string.");else if(!this.validInputTextTypes.has(this.type))throw RangeError("DiscordInputText `type` prop must be one of: 'short', 'paragraph'")}valueIsNotNullOrUndefined(N){return N!==void 0&&N!==null}handleInputChange(N){let z=N?.target;if(this.value=z instanceof HTMLTextAreaElement||z instanceof HTMLInputElement?z.value:"",z instanceof HTMLTextAreaElement||z instanceof HTMLInputElement){let U=z.value.length;if(U===0&&this.minLength===0&&this.valueIsNotNullOrUndefined(this.maxLength)&&this.required)this.hasWarning=!0;else this.hasWarning=U<this.minLength;this.calculatedMaxLength=this.maxLength-U,this.calculatedCharactersCount=U}let te=this.shadowRoot?.querySelector("div.discord-text-input-message-needed-input"),re=this.shadowRoot?.querySelector("div.discord-text-input-message-needed-min-length");if(z.value.length>=this.minLength&&re instanceof HTMLDivElement&&re.style.display)re.style.opacity="0",globalThis.setTimeout(()=>{re.style.display=""},1000);if(te instanceof HTMLDivElement&&te.style.display)te.style.opacity="0",globalThis.setTimeout(()=>{te.style.display=""},1000)}static{ze(e,s)}};return ke=e})();var on=j`
<path
	fill="currentColor"
	fill-rule="evenodd"
	d="m16 7.6c0 .79-1.28 1.38-1.52 2.09s.44 2 0 2.59-1.84.35-2.46.8-.79 1.84-1.54 2.09-1.67-.8-2.47-.8-1.75 1-2.47.8-.92-1.64-1.54-2.09-2-.18-2.46-.8.23-1.84 0-2.59-1.54-1.3-1.54-2.09 1.28-1.38 1.52-2.09-.44-2 0-2.59 1.85-.35 2.48-.8.78-1.84 1.53-2.12 1.67.83 2.47.83 1.75-1 2.47-.8.91 1.64 1.53 2.09 2 .18 2.46.8-.23 1.84 0 2.59 1.54 1.3 1.54 2.09z"
/>
`;function xa(t){return g`<svg ${S(t)} class="discord-guild-badge" aria-hidden="false" width="16" height="16" viewBox="0 0 16 15.2">
		${on}
	</svg>`}var ln=j`
	<path
		d="M10.5906 6.39993L9.19223 7.29993C8.99246 7.39993 8.89258 7.39993 8.69281 7.29993C8.59293 7.19993 8.39317 7.09993 8.29328 6.99993C7.89375 6.89993 7.5941 6.99993 7.29445 7.19993L6.79504 7.49993L4.29797 9.19993C3.69867 9.49993 2.99949 9.39993 2.69984 8.79993C2.30031 8.29993 2.50008 7.59993 2.99949 7.19993L5.99598 5.19993C6.79504 4.69993 7.79387 4.49993 8.69281 4.69993C9.49188 4.89993 10.0912 5.29993 10.5906 5.89993C10.7904 6.09993 10.6905 6.29993 10.5906 6.39993Z"
		fill="currentColor"
	/>
	<path
		d="M13.4871 7.79985C13.4871 8.19985 13.2874 8.59985 12.9877 8.79985L9.89135 10.7999C9.29206 11.1999 8.69276 11.3999 7.99358 11.3999C7.69393 11.3999 7.49417 11.3999 7.19452 11.2999C6.39545 11.0999 5.79616 10.6999 5.29674 10.0999C5.19686 9.89985 5.29674 9.69985 5.39663 9.59985L6.79499 8.69985C6.89487 8.59985 7.09463 8.59985 7.19452 8.69985C7.39428 8.79985 7.59405 8.89985 7.69393 8.99985C8.09346 8.99985 8.39311 8.99985 8.69276 8.79985L9.39194 8.39985L11.3896 6.99985L11.6892 6.79985C12.1887 6.49985 12.9877 6.59985 13.2874 7.09985C13.4871 7.39985 13.4871 7.59985 13.4871 7.79985Z"
		fill="currentColor"
	/>
`;function za(t={}){return g`<svg ${S(t)} class="partner-badge-overlay" aria-hidden="false" width="16" height="16" viewBox="0 0 16 16">
		${ln}
	</svg>`}var nn=j`
	<path d="M7.4,11.17,4,8.62,5,7.26l2,1.53L10.64,4l1.36,1Z" fill="currentColor" />
`;function wa(t={}){return g`<svg ${S(t)} class="verified-badge-overlay" aria-hidden="false" width="16" height="16" viewBox="0 0 16 15.2">
		${nn}
	</svg>`}var ct=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ce=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},cn=(()=>{let t=[Z("discord-invite")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[];var ne=class extends a{static{e=this}static{let B=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b()],p=[b({type:Number})],d=[b({type:Number})],J=[b({type:Boolean})],L=[b({type:Boolean})],C=[b({attribute:"invite-title"})],fe=[b({attribute:"join-btn"})],oe=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],ct(this,null,u,{kind:"accessor",name:"icon",static:!1,private:!1,access:{has:(w)=>("icon"in w),get:(w)=>w.icon,set:(w,T)=>{w.icon=T}},metadata:B},n,h),ct(this,null,v,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(w)=>("name"in w),get:(w)=>w.name,set:(w,T)=>{w.name=T}},metadata:B},m,o),ct(this,null,r,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(w)=>("url"in w),get:(w)=>w.url,set:(w,T)=>{w.url=T}},metadata:B},_,f),ct(this,null,p,{kind:"accessor",name:"online",static:!1,private:!1,access:{has:(w)=>("online"in w),get:(w)=>w.online,set:(w,T)=>{w.online=T}},metadata:B},c,l),ct(this,null,d,{kind:"accessor",name:"members",static:!1,private:!1,access:{has:(w)=>("members"in w),get:(w)=>w.members,set:(w,T)=>{w.members=T}},metadata:B},D,H),ct(this,null,J,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(w)=>("verified"in w),get:(w)=>w.verified,set:(w,T)=>{w.verified=T}},metadata:B},x,y),ct(this,null,L,{kind:"accessor",name:"partnered",static:!1,private:!1,access:{has:(w)=>("partnered"in w),get:(w)=>w.partnered,set:(w,T)=>{w.partnered=T}},metadata:B},I,k),ct(this,null,C,{kind:"accessor",name:"inviteTitle",static:!1,private:!1,access:{has:(w)=>("inviteTitle"in w),get:(w)=>w.inviteTitle,set:(w,T)=>{w.inviteTitle=T}},metadata:B},R,ae),ct(this,null,fe,{kind:"accessor",name:"joinBtn",static:!1,private:!1,access:{has:(w)=>("joinBtn"in w),get:(w)=>w.joinBtn,set:(w,T)=>{w.joinBtn=T}},metadata:B},W,E),ct(this,null,oe,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(w)=>("lightTheme"in w),get:(w)=>w.lightTheme,set:(w,T)=>{w.lightTheme=T}},metadata:B},ee,G),ct(null,i={value:e},t,{kind:"class",name:e.name,metadata:B},null,s),ne=e=i.value,B)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:B})}static styles=F`
		:host {
			background-color: #2f3136;
			border-radius: 4px;
			padding: 16px;
			max-width: 432px;
			min-width: 160px;
			width: 100%;
			box-sizing: border-box;
			display: flex;
			flex-direction: column;
		}

		:host([light-theme]) {
			background-color: #f2f3f5;
		}

		:host .discord-invite-header {
			font-weight: 700;
			font-size: 12px;
			line-height: 16px;
			margin-bottom: 12px;
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
			text-transform: uppercase;
			color: #b9bbbe;
		}

		:host([light-theme]) .discord-invite-header {
			color: #4f5660;
		}

		:host .discord-invite-root {
			display: flex;
			flex-flow: row wrap;
			gap: 16px;
		}

		:host .discord-invite-icon {
			background-color: #36393f;
			border-radius: 15px;
			margin-right: 16px;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			width: 50px;
			height: 50px;
		}

		:host([light-theme]) .discord-invite-icon {
			background-color: #fff;
		}

		:host .discord-invite-info {
			font-family: 'gg sans', 'Noto Sans', WhitneyMedium, Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			display: flex;
			flex: 1000 0 auto;
			align-items: center;
			max-width: 100%;
			display: flex;
		}

		.discord-invite-info-text-ellipsis {
			overflow: hidden;
			text-overflow: ellipsis;
		}

		:host .discord-invite-title {
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
			margin-bottom: 2px;
			color: white;
			font-size: 16px;
			line-height: 20px;
			font-weight: 700;
			display: flex;
			flex-direction: row;
		}

		:host([light-theme]) .discord-invite-title {
			color: #060607;
		}

		:host .discord-invite-name {
			flex: 1 1 auto;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		:host .discord-invite-counts {
			display: flex;
			align-items: center;
			flex-wrap: wrap;
			font-size: 14px;
			font-weight: 600;
			text-overflow: ellipsis;
			overflow: hidden;
			color: #b9bbbe;
			line-height: 16px;
		}

		:host .discord-invite-counts-info {
			text-overflow: ellipsis;
			overflow: hidden;
			display: flex;
			align-items: center;
		}

		:host .discord-invite-status {
			display: block;
			margin-right: 4px;
			width: 8px;
			height: 8px;
			border-radius: 50%;
			background-color: #747f8d;
		}

		:host .discord-invite-status-online {
			background-color: #3ba55d;
		}

		:host .discord-invite-count {
			-webkit-box-flex: 0;
			-ms-flex: 0 1 auto;
			flex: 0 1 auto;
			margin-right: 8px;
			color: #b9bbbe;
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
		}

		:host .discord-invite-join {
			display: flex;
			justify-content: center;
			align-items: center;
			height: 40px;
			padding: 0 20px;
			align-self: center;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			line-height: 20px;
			border-radius: 3px;
			font-size: 14px;
			font-weight: 600;
			color: white !important;
			background-color: #3ba55d;
			-webkit-transition: background-color 0.17s ease;
			transition: background-color 0.17s ease;
			text-decoration: none;
			box-sizing: border-box;
			flex: 1 0 auto;
		}

		:host .discord-invite-join:hover {
			background-color: #2d7d46;
		}

		:host .discord-invite-badge {
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			margin-right: 8px;
			width: 16px;
			height: 16px;
			align-self: center;
			position: relative;
		}

		:host .discord-invite-badge-verified {
			color: #3ba55d;
		}

		:host .discord-invite-badge-partnered {
			color: #5865f2;
		}

		:host .discord-invite-badge-container {
			position: absolute;
			top: -0.05px;
			left: 0.05px;
			right: 0;
			bottom: 0;
			display: flex;
			align-items: center;
			justify-content: center;
			pointer-events: none;
			color: white;
		}

		:host([light-theme]) .discord-invite-counts,
		:host([light-theme]) .discord-invite-count {
			color: #4f5660;
		}
	`;#e=Ce(this,n,Di.blue);get icon(){return this.#e}set icon(B){this.#e=B}#t=(Ce(this,h),Ce(this,m,"Discord Server"));get name(){return this.#t}set name(B){this.#t=B}#i=(Ce(this,o),Ce(this,_,void 0));get url(){return this.#i}set url(B){this.#i=B}#s=(Ce(this,f),Ce(this,c,0));get online(){return this.#s}set online(B){this.#s=B}#a=(Ce(this,l),Ce(this,D,0));get members(){return this.#a}set members(B){this.#a=B}#r=(Ce(this,H),Ce(this,x,!1));get verified(){return this.#r}set verified(B){this.#r=B}#o=(Ce(this,y),Ce(this,I,!1));get partnered(){return this.#o}set partnered(B){this.#o=B}#l=(Ce(this,k),Ce(this,R,"You've been invited to join a server"));get inviteTitle(){return this.#l}set inviteTitle(B){this.#l=B}#n=(Ce(this,ae),Ce(this,W,"Join"));get joinBtn(){return this.#n}set joinBtn(B){this.#n=B}#c=(Ce(this,E),Ce(this,ee,!1));get lightTheme(){return this.#c}set lightTheme(B){this.#c=B}render(){return g`<div class="discord-invite-header">${this.inviteTitle}</div>
			<div class="discord-invite-root">
				<div class="discord-invite-info">
					<img class="discord-invite-icon" src=${Q(this.icon)} alt=${Q(this.name)} />
					<div class="discord-invite-info-text-ellipsis">
						<div class="discord-invite-title">
							${P(this.verified&&!this.partnered||!this.verified&&this.partnered,()=>g`<div class="discord-invite-badge">
										${xa({"aria-label":this.partnered?"Discord Partner":"Verified",class:`discord-invite-badge-${this.partnered?"partnered":"verified"}`})}
										<div class="discord-invite-badge-container">
											${this.partnered?za():wa()}
										</div>
									</div>`)}
							<span class="discord-invite-name">${this.name}</span>
						</div>
						<div class="discord-invite-counts">
							<div class="discord-invite-counts-info">
								<i class="discord-invite-status discord-invite-status-online"></i>
								<span class="discord-invite-count">${this.online.toLocaleString()} Online</span>
							</div>
							<div class="discord-invite-counts-info">
								<i class="discord-invite-status"></i>
								<span class="discord-invite-count">${this.members.toLocaleString()} Members</span>
							</div>
						</div>
					</div>
				</div>
				<a class="discord-invite-join" href=${Q(this.url)} target="_blank" rel="noopener noreferrer">${this.joinBtn}</a>
			</div>`}constructor(){super(...arguments);Ce(this,G)}static{Ce(e,s)}};return ne=e})();var hn=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},dn=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},mn=(()=>{let t=[Z("discord-italic")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(hn(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host > em {
			font-style: italic;
		}
	`;render(){return g`
			<em>
				<slot></slot>
			</em>
		`}static{dn(e,s)}};return u=e})();var pn=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},fn=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},un=(()=>{let t=[Z("discord-list-item")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(pn(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host > li {
			margin-bottom: 4px;
		}
	`;checkParentElement(){if(this.parentElement?.tagName.toLowerCase()!=="discord-unordered-list"&&this.parentElement?.tagName.toLowerCase()!=="discord-ordered-list")throw new Ve("All <discord-list-item> components must be direct children of <discord-unordered-list> or <discord-ordered-list>.")}render(){return this.checkParentElement(),g`<li><slot></slot></li>`}static{fn(e,s)}};return u=e})();function gn(t){return t.startsWith("#")?t.slice(1):t}function vn(t){let i=t.length===3||t.length===4,s=i?`${t.slice(0,1)}${t.slice(0,1)}`:t.slice(0,2),e=i?`${t.slice(1,2)}${t.slice(1,2)}`:t.slice(2,4),a=i?`${t.slice(2,3)}${t.slice(2,3)}`:t.slice(4,6),u=(i?`${t.slice(3,4)}${t.slice(3,4)}`:t.slice(6,8))||"ff";return{r:s,g:e,b:a,a:u}}function Is(t){return Number.parseInt(t,16)}function _n({r:t,g:i,b:s,a:e}){return{r:Is(t),g:Is(i),b:Is(s),a:Number((Is(e)/255).toFixed(2))}}function bn(t){return typeof t==="number"||typeof t==="string"&&Number.isFinite(Number(t))}function yn(t,i){let{r:s,g:e,b:a,a:u}=t,n=bn(i)?i:u;return`rgba(${s}, ${e}, ${a}, ${n})`}function Os(t,i){let s=gn(t),e=vn(s),a=_n(e);return yn(a,i)}var xn=j`
	<path
		fill-rule="evenodd"
		clip-rule="evenodd"
		fill="currentColor"
		d="M18.5 23c.88 0 1.7-.25 2.4-.69l1.4 1.4a1 1 0 0 0 1.4-1.42l-1.39-1.4A4.5 4.5 0 1 0 18.5 23Zm0-2a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5Z"
	/>
	<path
		fill="currentColor"
		d="M3 3a1 1 0 0 0 0 2h18a1 1 0 1 0 0-2H3ZM2 8a1 1 0 0 1 1-1h18a1 1 0 1 1 0 2H3a1 1 0 0 1-1-1ZM3 11a1 1 0 1 0 0 2h11a1 1 0 1 0 0-2H3ZM2 16a1 1 0 0 1 1-1h8a1 1 0 1 1 0 2H3a1 1 0 0 1-1-1ZM3 19a1 1 0 1 0 0 2h8a1 1 0 1 0 0-2H3Z"
	/>
`;function ka(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-label="Browse Channels"
		aria-hidden="false"
		role="img"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${xn}
	</svg>`}var zn=j`
	<path
		fill="currentColor"
		d="M21.487 5.126L12.487 0.126C12.184 -0.042 11.818 -0.042 11.515 0.126L2.51498 5.126C2.19798 5.302 2.00098 5.636 2.00098 5.999C2.00098 6.693 2.11498 22.999 12.001 22.999C21.887 22.999 22.001 6.693 22.001 5.999C22.001 5.636 21.804 5.302 21.487 5.126ZM12.001 5.999C13.382 5.999 14.501 7.118 14.501 8.499C14.501 9.88 13.382 10.999 12.001 10.999C10.62 10.999 9.50098 9.88 9.50098 8.499C9.50098 7.118 10.62 5.999 12.001 5.999ZM8.25098 16C8.25098 13.699 9.69998 12.25 12.001 12.25C14.302 12.25 15.751 13.699 15.751 16H8.25098Z"
	/>
`;function Ma(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-label="Customise Community"
		aria-hidden="false"
		role="img"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${zn}
	</svg>`}var wn=j`
	<path
		d="M11 3a1 1 0 1 1 2 0v2h5.75c.16 0 .3.07.4.2l2.63 3.5a.5.5 0 0 1 0 .6l-2.63 3.5a.5.5 0 0 1-.4.2H13v5h2a2 2 0 0 1 2 2v1a1 1 0 0 1-1 1H8a1 1 0 0 1-1-1v-1c0-1.1.9-2 2-2h2v-5H2.8a.5.5 0 0 1-.44-.72L3.9 9.22a.5.5 0 0 0 0-.44L2.36 5.72A.5.5 0 0 1 2.81 5H11V3Z"
		fill="currentColor"
	/>
`;function Ta(t={}){return g`<svg
		${S(t)}
		class="discord-mention-icon"
		aria-label="Server Guide"
		aria-hidden="false"
		role="img"
		width="24"
		height="24"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${wn}
	</svg>`}var Wi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},xt=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},kn=(()=>{let t=[Z("discord-mention")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[];var d=class extends a{static{e=this}static{let D=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean,reflect:!0})],v=[b({reflect:!0})],r=[b({reflect:!0})],p=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Wi(this,null,u,{kind:"accessor",name:"highlight",static:!1,private:!1,access:{has:(H)=>("highlight"in H),get:(H)=>H.highlight,set:(H,J)=>{H.highlight=J}},metadata:D},n,h),Wi(this,null,v,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(H)=>("type"in H),get:(H)=>H.type,set:(H,J)=>{H.type=J}},metadata:D},m,o),Wi(this,null,r,{kind:"accessor",name:"color",static:!1,private:!1,access:{has:(H)=>("color"in H),get:(H)=>H.color,set:(H,J)=>{H.color=J}},metadata:D},_,f),Wi(this,null,p,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(H)=>("lightTheme"in H),get:(H)=>H.lightTheme,set:(H,J)=>{H.lightTheme=J}},metadata:D},c,l),Wi(null,i={value:e},t,{kind:"class",name:e.name,metadata:D},null,s),d=e=i.value,D)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:D})}static styles=F`
		:host {
			color: #e3e7f8;
			background-color: hsla(235, 85.6%, 64.7%, 0.3);
			font-weight: 500;
			padding: 0 2px;
			border-radius: 3px;
			unicode-bidi: -moz-plaintext;
			unicode-bidi: plaintext;
			-webkit-transition:
				background-color 50ms ease-out,
				color 50ms ease-out;
			transition:
				background-color 50ms ease-out,
				color 50ms ease-out;
			cursor: pointer;
		}

		:host([type='role']) {
			background-color: rgba(#e3e7f8, 0.1);
		}

		:host([type='channel']) {
			position: relative;
		}

		:host([type='voice']),
		:host([type='locked']),
		:host([type='thread']),
		:host([type='forum']) {
			position: relative;
		}

		:host(:hover) {
			color: #fff;
			background-color: hsl(235, 85.6%, 64.7%);
		}

		:host([highlight][type='user']:hover) {
			text-decoration: underline;
			text-underline-offset: 1px;
		}

		:host([light-theme]) {
			color: #5865f2;
			background-color: hsla(235, 85.6%, 64.7%, 0.15);
		}

		:host([light-theme]:hover) {
			color: #ffffff;
			background-color: hsl(235, 85.6%, 64.7%);
		}

		.discord-mention-icon {
			width: 1rem;
			height: 1rem;
			margin-right: 4px;
			vertical-align: middle;
			margin-bottom: 0.2rem;
		}

		.no-wrap {
			white-space: nowrap;
		}
	`;#e=xt(this,n,!1);get highlight(){return this.#e}set highlight(D){this.#e=D}#t=(xt(this,h),xt(this,m,"user"));get type(){return this.#t}set type(D){this.#t=D}#i=(xt(this,o),xt(this,_,void 0));get color(){return this.#i}set color(D){this.#i=D}setHoverColor=(xt(this,f),()=>{if(this.color)this.style.backgroundColor=Os(this.color,0.3)});resetHoverColor=()=>{if(this.color)this.style.backgroundColor=Os(this.color,0.1)};#s=xt(this,c,!1);get lightTheme(){return this.#s}set lightTheme(D){this.#s=D}connectedCallback(){if(super.connectedCallback(),this.color&&this.type==="role")this.addEventListener("mouseover",this.setHoverColor),this.addEventListener("mouseout",this.resetHoverColor)}disconnectedCallback(){this.removeEventListener("mouseover",this.setHoverColor),this.removeEventListener("mouseout",this.resetHoverColor),super.disconnectedCallback()}willUpdate(){if(this.color){if(this.style.color=this.color,this.type==="role")this.style.backgroundColor=Os(this.color,0.1)}}render(){return g`<span class="no-wrap"
				>${fi(this.type,[["channel",()=>Si()],["user",()=>g`@`],["role",()=>g`@`],["voice",()=>Li()],["locked",()=>Vi()],["thread",()=>Hi()],["forum",()=>ji()],["server-guide",()=>Ta()],["channels-and-roles",()=>ka()],["customize-community",()=>Ma()],["slash",()=>g`/`]])}</span
			><slot></slot>`}constructor(){super(...arguments);xt(this,l)}static{xt(e,s)}};return d=e})();var Mn=j`
 	<path 
		fill="currentColor" 
 		d="M15.56 11.77c.2-.1.44.02.44.23a4 4 0 1 1-4-4c.21 0 .33.25.23.44a2.5 2.5 0 0 0 3.32 3.32Z"
 	/>
  	<path 
		fill="currentColor" 
  		fill-rule="evenodd" 
  		d="M22.89 11.7q.105.3 0 .6C22.27 13.9 19.1 21 12 21c-7.11 0-10.27-7.11-10.89-8.7a.83.83 0 0 1 0-.6C1.73 10.1 4.9 3 12 3c7.11 0 10.27 7.11 10.89 8.7m-4.5-3.62A15.1 15.1 0 0 1 20.85 12c-.38.88-1.18 2.47-2.46 3.92C16.87 17.62 14.8 19 12 19s-4.87-1.38-6.39-3.08A15.1 15.1 0 0 1 3.15 12c.38-.88 1.18-2.47 2.46-3.92C7.13 6.38 9.2 5 12 5s4.87 1.38 6.39 3.08" 
  		clip-rule="evenodd"
  	/>
`;function Ca(t={}){return g`<svg
		${S(t)}
		class="discord-message-ephemeral-icon"
		aria-hidden="false"
		width="16"
		height="16"
		viewBox="0 0 24 24"
		xmlns="http://www.w3.org/2000/svg"
	>
		${Mn}
	</svg>`}var we=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},he=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Tn=(()=>{let t=[Z("discord-message")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[],ne,B=[],w=[],T,A=[],de=[],ke,N=[],z=[],te,re=[],U=[],ge,wt=[],kt=[],Mt,Tt=[],Ct=[],Et,$t=[],Dt=[],jt,St=[],Ht=[],Vt,ie=[],O=[],le,gt=[],Lt=[],Rt,K=[],V=[],me,Gi=[],vi=[],Be,Ji=[],Ka=[],er,tr=[],ir=[];var sr=class extends a{static{e=this}static{let Y=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b()],p=[b({type:Boolean})],d=[b({type:Boolean})],J=[b({type:Boolean,attribute:"official-app"})],L=[b({type:Boolean})],C=[b({type:Boolean})],fe=[b({type:Boolean})],oe=[b({attribute:"role-color"})],ne=[b({attribute:"role-icon"})],T=[b({attribute:"role-name"})],ke=[b({attribute:"clan-icon"})],te=[b({attribute:"clan-tag"})],ge=[b({type:Boolean,reflect:!0})],Mt=[b({type:Boolean,reflect:!0})],Et=[b({type:String,converter:(M)=>Nt(M,!1,!1),attribute:!0})],jt=[b({type:Boolean,attribute:"twenty-four"})],Vt=[b({type:Boolean,attribute:"message-body-only"})],le=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Rt=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],me=[se({context:da}),b({type:Boolean,reflect:!0,attribute:"no-background"})],Be=[b({type:Boolean,reflect:!0,attribute:"has-thread"})],er=[b({reflect:!1,attribute:"dismiss-message-clicked"})],we(this,null,u,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(M)=>("profile"in M),get:(M)=>M.profile,set:(M,X)=>{M.profile=X}},metadata:Y},n,h),we(this,null,v,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(M)=>("author"in M),get:(M)=>M.author,set:(M,X)=>{M.author=X}},metadata:Y},m,o),we(this,null,r,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(M)=>("avatar"in M),get:(M)=>M.avatar,set:(M,X)=>{M.avatar=X}},metadata:Y},_,f),we(this,null,p,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(M)=>("bot"in M),get:(M)=>M.bot,set:(M,X)=>{M.bot=X}},metadata:Y},c,l),we(this,null,d,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(M)=>("server"in M),get:(M)=>M.server,set:(M,X)=>{M.server=X}},metadata:Y},D,H),we(this,null,J,{kind:"accessor",name:"officialApp",static:!1,private:!1,access:{has:(M)=>("officialApp"in M),get:(M)=>M.officialApp,set:(M,X)=>{M.officialApp=X}},metadata:Y},x,y),we(this,null,L,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(M)=>("verified"in M),get:(M)=>M.verified,set:(M,X)=>{M.verified=X}},metadata:Y},I,k),we(this,null,C,{kind:"accessor",name:"op",static:!1,private:!1,access:{has:(M)=>("op"in M),get:(M)=>M.op,set:(M,X)=>{M.op=X}},metadata:Y},R,ae),we(this,null,fe,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(M)=>("edited"in M),get:(M)=>M.edited,set:(M,X)=>{M.edited=X}},metadata:Y},W,E),we(this,null,oe,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(M)=>("roleColor"in M),get:(M)=>M.roleColor,set:(M,X)=>{M.roleColor=X}},metadata:Y},ee,G),we(this,null,ne,{kind:"accessor",name:"roleIcon",static:!1,private:!1,access:{has:(M)=>("roleIcon"in M),get:(M)=>M.roleIcon,set:(M,X)=>{M.roleIcon=X}},metadata:Y},B,w),we(this,null,T,{kind:"accessor",name:"roleName",static:!1,private:!1,access:{has:(M)=>("roleName"in M),get:(M)=>M.roleName,set:(M,X)=>{M.roleName=X}},metadata:Y},A,de),we(this,null,ke,{kind:"accessor",name:"clanIcon",static:!1,private:!1,access:{has:(M)=>("clanIcon"in M),get:(M)=>M.clanIcon,set:(M,X)=>{M.clanIcon=X}},metadata:Y},N,z),we(this,null,te,{kind:"accessor",name:"clanTag",static:!1,private:!1,access:{has:(M)=>("clanTag"in M),get:(M)=>M.clanTag,set:(M,X)=>{M.clanTag=X}},metadata:Y},re,U),we(this,null,ge,{kind:"accessor",name:"highlight",static:!1,private:!1,access:{has:(M)=>("highlight"in M),get:(M)=>M.highlight,set:(M,X)=>{M.highlight=X}},metadata:Y},wt,kt),we(this,null,Mt,{kind:"accessor",name:"ephemeral",static:!1,private:!1,access:{has:(M)=>("ephemeral"in M),get:(M)=>M.ephemeral,set:(M,X)=>{M.ephemeral=X}},metadata:Y},Tt,Ct),we(this,null,Et,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(M)=>("timestamp"in M),get:(M)=>M.timestamp,set:(M,X)=>{M.timestamp=X}},metadata:Y},$t,Dt),we(this,null,jt,{kind:"accessor",name:"twentyFour",static:!1,private:!1,access:{has:(M)=>("twentyFour"in M),get:(M)=>M.twentyFour,set:(M,X)=>{M.twentyFour=X}},metadata:Y},St,Ht),we(this,null,Vt,{kind:"accessor",name:"messageBodyOnly",static:!1,private:!1,access:{has:(M)=>("messageBodyOnly"in M),get:(M)=>M.messageBodyOnly,set:(M,X)=>{M.messageBodyOnly=X}},metadata:Y},ie,O),we(this,null,le,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(M)=>("lightTheme"in M),get:(M)=>M.lightTheme,set:(M,X)=>{M.lightTheme=X}},metadata:Y},gt,Lt),we(this,null,Rt,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(M)=>("compactMode"in M),get:(M)=>M.compactMode,set:(M,X)=>{M.compactMode=X}},metadata:Y},K,V),we(this,null,me,{kind:"accessor",name:"noBackground",static:!1,private:!1,access:{has:(M)=>("noBackground"in M),get:(M)=>M.noBackground,set:(M,X)=>{M.noBackground=X}},metadata:Y},Gi,vi),we(this,null,Be,{kind:"accessor",name:"hasThread",static:!1,private:!1,access:{has:(M)=>("hasThread"in M),get:(M)=>M.hasThread,set:(M,X)=>{M.hasThread=X}},metadata:Y},Ji,Ka),we(this,null,er,{kind:"accessor",name:"dismissMessageClicked",static:!1,private:!1,access:{has:(M)=>("dismissMessageClicked"in M),get:(M)=>M.dismissMessageClicked,set:(M,X)=>{M.dismissMessageClicked=X}},metadata:Y},tr,ir),we(null,i={value:e},t,{kind:"class",name:e.name,metadata:Y},null,s),sr=e=i.value,Y)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:Y})}static styles=F`
		:host {
			color: #dcddde;
			display: flex;
			flex-direction: column;
			font-size: 0.9em;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;

			position: relative;
			word-wrap: break-word;
			-webkit-user-select: text;
			-moz-user-select: text;
			-ms-user-select: text;
			user-select: text;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			min-height: 1.375rem;
			padding-left: 1em;
			padding-right: 48px;
			margin-top: inherit;
			margin-bottom: inherit;
			line-height: 16px;
		}

		.discord-message-inner {
			display: flex;
			position: relative;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
		}

		.discord-message-inner-center {
			align-items: center;
		}

		:host([message-body-only]) {
			margin-top: 0px !important;
			padding-top: 0.125rem !important;
			padding-bottom: 0.0625rem !important;
		}

		:host([highlight]),
		:host([ephemeral]) {
			padding-right: 5px;
			position: relative;
		}

		:host([highlight])::before,
		:host([ephemeral])::before {
			content: '';
			position: absolute;
			display: block;
			top: 0;
			left: 0;
			bottom: 0;
			pointer-events: none;
			width: 2px;
		}

		:host([highlight]) {
			background-color: rgba(250, 166, 26, 0.1);
		}

		:host([highlight][light-theme]) {
			background-color: rgba(250, 166, 26, 0.1);
		}

		:host([highlight])::before {
			background-color: #faa61a;
		}

		:host([light-theme][highlight])::before {
			background-color: #af7615;
		}

		:host([ephemeral]) {
			background-color: rgba(88, 101, 242, 0.05);
		}

		:host([ephemeral]:hover) {
			background-color: rgba(88, 101, 242, 0.1);
		}

		:host([ephemeral])::before {
			background-color: #5865f2;
		}

		:host([light-theme]) {
			color: #2e3338;
			border-color: #eceeef;
		}

		.discord-author-avatar {
			margin-right: 16px;
			margin-top: 5px;
			min-width: 40px;
			z-index: 1;
			display: flex;
		}

		.discord-author-avatar img {
			width: 40px;
			height: 40px;
			border-radius: 50%;
			cursor: pointer;
		}

		.discord-message-timestamp {
			color: #72767d;
			font-size: 12px;
			margin-left: 3px;
		}

		.discord-message-body-only-indent {
			width: 56px;
		}

		:host(:hover) .discord-message-timestamp-hover::before {
			content: attr(datetime);
		}

		:host([light-theme]) .discord-message-timestamp {
			color: #747f8d;
		}

		.discord-message-edited {
			color: #72767d;
			font-size: 10px;
		}

		:host([light-theme]) .discord-message-edited {
			color: #99aab5;
		}

		.discord-message-content {
			width: 100%;
			line-height: 160%;
			font-weight: normal;
			padding-top: 2px;
		}

		.discord-message-body {
			font-size: 1rem;
			font-weight: 400;
			word-break: break-word;
			position: relative;
		}

		:host([light-theme]) .discord-message-timestamp,
		:host([compact-mode]) .discord-message:hover .discord-message-timestamp {
			color: #99aab5;
		}

		:host([light-theme][compact-mode]).discord-message-timestamp {
			color: #d1d9de;
		}

		:host([compact-mode]) .discord-message-timestamp {
			display: inline-block;
			width: 3.1rem;
			text-align: right;
			font-size: 0.6875rem;
			line-height: 1.375rem;
			margin-right: 0.375rem;
			margin-left: 0;
			text-indent: 0;
		}

		:host([compact-mode]) .discord-message-body {
			line-height: 1.375rem;
			padding-left: 10px;
			margin-left: -6px;
		}

		:host([compact-mode]) .discord-message-compact-indent {
			padding-left: 10px;
		}

		:host .discord-message-markup {
			font-size: 1rem;
			line-height: 1.375rem;
			word-wrap: break-word;
			user-select: text;
			font-weight: 400;
			display: inline;
		}

		:host(:hover) {
			background-color: hsl(0 calc(1 * 0%) 0.8%/0.03);
		}

		:host([highlight]:hover) {
			background-color: hsl(40 calc(1 * 86.4%) 56.9%/0.08);
		}

		:host([has-thread]):after {
			width: 2rem;
			left: 2.2rem;
			top: 4.8rem;
			border-left: 2px solid #4f545c !important;
			border-bottom: 2px solid #4f545c !important;
			border-bottom-left-radius: 8px !important;
			bottom: 29px;
			content: '';
			position: absolute;
		}

		:host([light-theme][has-Thread]):after {
			border-color: #747f8d !important;
		}

		.discord-message-ephemeral {
			margin-top: 4px;
			font-size: 12px;
			font-weight: 400;
			color: #72767d;
		}

		:host([light-theme]) .discord-message-ephemeral {
			color: #747f8d;
		}

		.discord-message-ephemeral .discord-message-ephemeral-link {
			color: #00aff4;
			font-weight: 500;
			cursor: pointer;
		}

		.discord-message-ephemeral .discord-message-ephemeral-link:hover {
			text-decoration: underline;
		}

		.discord-message-ephemeral .discord-message-ephemeral-icon {
			margin-right: 4px;
			vertical-align: text-bottom;
		}
	`;#e=he(this,n,void 0);get profile(){return this.#e}set profile(Y){this.#e=Y}#t=(he(this,h),he(this,m,"User"));get author(){return this.#t}set author(Y){this.#t=Y}#i=(he(this,o),he(this,_,void 0));get avatar(){return this.#i}set avatar(Y){this.#i=Y}#s=(he(this,f),he(this,c,!1));get bot(){return this.#s}set bot(Y){this.#s=Y}#a=(he(this,l),he(this,D,!1));get server(){return this.#a}set server(Y){this.#a=Y}#r=(he(this,H),he(this,x,!1));get officialApp(){return this.#r}set officialApp(Y){this.#r=Y}#o=(he(this,y),he(this,I,!1));get verified(){return this.#o}set verified(Y){this.#o=Y}#l=(he(this,k),he(this,R,!1));get op(){return this.#l}set op(Y){this.#l=Y}#n=(he(this,ae),he(this,W,!1));get edited(){return this.#n}set edited(Y){this.#n=Y}#c=(he(this,E),he(this,ee,void 0));get roleColor(){return this.#c}set roleColor(Y){this.#c=Y}#h=(he(this,G),he(this,B,void 0));get roleIcon(){return this.#h}set roleIcon(Y){this.#h=Y}#d=(he(this,w),he(this,A,void 0));get roleName(){return this.#d}set roleName(Y){this.#d=Y}#m=(he(this,de),he(this,N,void 0));get clanIcon(){return this.#m}set clanIcon(Y){this.#m=Y}#p=(he(this,z),he(this,re,void 0));get clanTag(){return this.#p}set clanTag(Y){this.#p=Y}#f=(he(this,U),he(this,wt,!1));get highlight(){return this.#f}set highlight(Y){this.#f=Y}#u=(he(this,kt),he(this,Tt,!1));get ephemeral(){return this.#u}set ephemeral(Y){this.#u=Y}#g=(he(this,Ct),he(this,$t,new Date));get timestamp(){return this.#g}set timestamp(Y){this.#g=Y}#v=(he(this,Dt),he(this,St,!1));get twentyFour(){return this.#v}set twentyFour(Y){this.#v=Y}#_=(he(this,Ht),he(this,ie,!1));get messageBodyOnly(){return this.#_}set messageBodyOnly(Y){this.#_=Y}#b=(he(this,O),he(this,gt,!1));get lightTheme(){return this.#b}set lightTheme(Y){this.#b=Y}#y=(he(this,Lt),he(this,K,!1));get compactMode(){return this.#y}set compactMode(Y){this.#y=Y}#x=(he(this,V),he(this,Gi,!1));get noBackground(){return this.#x}set noBackground(Y){this.#x=Y}#z=(he(this,vi),he(this,Ji,!1));get hasThread(){return this.#z}set hasThread(Y){this.#z=Y}#w=(he(this,Ka),he(this,tr,()=>{}));get dismissMessageClicked(){return this.#w}set dismissMessageClicked(Y){this.#w=Y}willUpdate(){this.hasThread=Array.from(this.children).some((Y)=>Y.tagName.toLowerCase()==="discord-thread"),this.highlight=this.highlight||Array.from(this.children).some((Y)=>Y.tagName.toLowerCase()==="discord-mention"&&Y.hasAttribute("highlight")&&(Y.type==="user"||Y.type==="role"))}handleSpaceToDismissMessage(Y){if(Y.code==="Space")Y.preventDefault(),Y.stopPropagation(),this.dismissMessageClicked?.()}render(){let Y={author:this.author,bot:this.bot,officialApp:this.officialApp,verified:this.verified,server:this.server,op:this.op,roleColor:this.roleColor,roleIcon:this.roleIcon,clanIcon:this.clanIcon,clanTag:this.clanTag,roleName:this.roleName},M=this.profile!==void 0&&Reflect.get(it,this.profile)||{},X={...Y,...M,avatar:this.resolveAvatar(M.avatar??this.avatar)},_i=Nt(this.timestamp,this.compactMode,this.twentyFour)??void 0;return g`
			<slot name="reply"></slot>
			<div
				class=${ue({"discord-message-inner":!0,"discord-message-inner-center":this.messageBodyOnly})}
			>
				${P(this.compactMode&&!this.messageBodyOnly,()=>g`<time datetime="${Q(_i)}" class="discord-message-timestamp">${_i}</time>`,()=>null)}
				${P(this.messageBodyOnly,()=>g`<time
							datetime="${Q(_i)}"
							class=${ue({"discord-message-timestamp":!0,"discord-message-timestamp-hover":!0,"discord-message-body-only-indent":!this.compactMode})}
						></time>`,()=>null)}
				${P(this.compactMode||this.messageBodyOnly,()=>null,()=>g`<div class="discord-author-avatar">
							<img src="${Q(X.avatar)}" alt="${Q(X.author)}" />
						</div>`)}

				<div class="discord-message-content">
					${P(this.compactMode||this.messageBodyOnly,()=>null,()=>g`
							<discord-author-info
								author=${X.author??""}
								?bot=${X.bot??!1}
								?server=${X.server??!1}
								?official-app=${X.officialApp??!1}
								?verified=${X.verified??!1}
								?op=${X.op??!1}
								role-color=${X.roleColor??""}
								role-icon=${X.roleIcon??""}
								role-name=${X.roleName??""}
								clan-icon=${X.clanIcon??""}
								clan-tag=${X.clanTag??""}
							></discord-author-info
							><time datetime="${Q(_i)}" class="discord-message-timestamp">${_i}</time>
						`)}
					<div class="discord-message-body">
						${P(this.compactMode,()=>g`<discord-author-info
									author=${X.author??""}
									?bot=${X.bot??!1}
									?server=${X.server??!1}
									?official-app=${X.officialApp??!1}
									?verified=${X.verified??!1}
									?op=${X.op??!1}
									role-color=${X.roleColor??""}
									role-icon=${X.roleIcon??""}
									role-name=${X.roleName??""}
									clan-icon=${X.clanIcon??""}
									clan-tag=${X.clanTag??""}
								></discord-author-info>`,()=>null)}<span class="discord-message-markup"><slot></slot></span>
						${P(this.edited,()=>g`<span class="discord-message-edited">(edited)</span>`,()=>null)}
					</div>
					<div class="discord-message-compact-indent">
						<slot name="attachments"></slot>
						<slot name="embeds"></slot>
						<slot name="components"></slot>
						<slot name="reactions"></slot>
						<slot name="thread"></slot>
						${P(this.ephemeral,()=>g`
								<div class="discord-message-ephemeral">
									${Ca()} Only you can see this •
									<span
										role="button"
										class="discord-message-ephemeral-link"
										@click=${this.dismissMessageClicked}
										@keydown=${this.handleSpaceToDismissMessage}
										>Dismiss message</span
									>
								</div>
							`,()=>null)}
					</div>
				</div>
			</div>
		`}resolveAvatar(Y){return Y===void 0?He.default:He[Y]??Y??He.default}constructor(){super(...arguments);he(this,ir)}static{he(e,s)}};return sr=e})();var Cn=j`
	<path fill="currentColor" d="M17.3 18.7a1 1 0 0 0 1.4-1.4L13.42 12l5.3-5.3a1 1 0 0 0-1.42-1.4L12 10.58l-5.3-5.3a1 1 0 0 0-1.4 1.42L10.58 12l-5.3 5.3a1 1 0 1 0 1.42 1.4L12 13.42l5.3 5.3Z"></path>
`;function Ea(t={}){return g`<svg ${S(t)} aria-hidden="false" aria-label="Close" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">
		${Cn}
	</svg>`}var En=j`
	<circle cx="12" cy="12" r="10" fill="transparent"></circle>
	<path fill="color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%)" fill-rule="evenodd" d="M12 23a11 11 0 1 0 0-22 11 11 0 0 0 0 22Zm1.44-15.94L13.06 14a1.06 1.06 0 0 1-2.12 0l-.38-6.94a1 1 0 0 1 1-1.06h.88a1 1 0 0 1 1 1.06Zm-.19 10.69a1.25 1.25 0 1 1-2.5 0 1.25 1.25 0 0 1 2.5 0Z" clip-rule="evenodd"></path>
`;function $a(t={}){return g`<svg ${S(t)} aria-hidden="false" aria-label="Warning" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">
		${En}
	</svg>`}var ut=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},je=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},$n=(()=>{let t=[Z("discord-modal")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[];var oe=class extends a{static{e=this}static{let ee=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b()],p=[b({reflect:!0,attribute:"modal-id"})],d=[b({reflect:!0,attribute:"modal-title"})],J=[b({reflect:!1,noAccessor:!0,attribute:!1})],L=[b({reflect:!1,noAccessor:!0,attribute:!1})],C=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],fe=[Se()],ut(this,null,u,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(G)=>("profile"in G),get:(G)=>G.profile,set:(G,ne)=>{G.profile=ne}},metadata:ee},n,h),ut(this,null,v,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(G)=>("author"in G),get:(G)=>G.author,set:(G,ne)=>{G.author=ne}},metadata:ee},m,o),ut(this,null,r,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(G)=>("avatar"in G),get:(G)=>G.avatar,set:(G,ne)=>{G.avatar=ne}},metadata:ee},_,f),ut(this,null,p,{kind:"accessor",name:"modalId",static:!1,private:!1,access:{has:(G)=>("modalId"in G),get:(G)=>G.modalId,set:(G,ne)=>{G.modalId=ne}},metadata:ee},c,l),ut(this,null,d,{kind:"accessor",name:"modalTitle",static:!1,private:!1,access:{has:(G)=>("modalTitle"in G),get:(G)=>G.modalTitle,set:(G,ne)=>{G.modalTitle=ne}},metadata:ee},D,H),ut(this,null,J,{kind:"accessor",name:"submitForm",static:!1,private:!1,access:{has:(G)=>("submitForm"in G),get:(G)=>G.submitForm,set:(G,ne)=>{G.submitForm=ne}},metadata:ee},x,y),ut(this,null,L,{kind:"accessor",name:"closeForm",static:!1,private:!1,access:{has:(G)=>("closeForm"in G),get:(G)=>G.closeForm,set:(G,ne)=>{G.closeForm=ne}},metadata:ee},I,k),ut(this,null,C,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(G)=>("lightTheme"in G),get:(G)=>G.lightTheme,set:(G,ne)=>{G.lightTheme=ne}},metadata:ee},R,ae),ut(this,null,fe,{kind:"accessor",name:"originalBodyOverflow",static:!1,private:!1,access:{has:(G)=>("originalBodyOverflow"in G),get:(G)=>G.originalBodyOverflow,set:(G,ne)=>{G.originalBodyOverflow=ne}},metadata:ee},W,E),ut(null,i={value:e},t,{kind:"class",name:e.name,metadata:ee},null,s),oe=e=i.value,ee)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:ee})}static styles=F`
		@keyframes modal-pop {
			0% {
				opacity: 0;
			}
		}

		*,
		:before,
		:after {
			border-width: 0 !important;
		}

		/* This does positioning, sizing, and transition */
		.discord-modal {
			pointer-events: none;
			position: fixed;
			top: 0;
			right: 0;
			bottom: 0;
			left: 0;
			margin: 0;
			display: grid;
			height: 100%;
			width: 100%;
			max-height: none;
			max-width: none;
			justify-items: center;
			padding: 0;
			opacity: 0;
			overscroll-behavior: contain;
			z-index: 1002;
			background-color: transparent;
			color: inherit;
			transition-duration: 0.2s;
			transition-timing-function: ease;
			transition-property: all;
			overflow: hidden;
		}

		.discord-modal-open,
		.discord-modal:target,
		.discord-modal-toggle:checked + .discord-modal,
		.discord-modal[open] {
			pointer-events: auto;
			visibility: visible;
			opacity: 1;
		}

		:where(.discord-modal) {
			align-items: center;
		}

		.discord-modal-box {
			display: none;
			flex-direction: column;
			min-height: 0;
			max-width: 100%;
			background-color: oklab(0.321088 -0.000220731 -0.00934622);
			transform: translate(0, 0) rotate(0) skew(0) skewY(0) scaleX(0.9) scaleY(0.9);
			transition-property: all;
			transition-timing-function: ease;
			transition-duration: 0.2s;
			box-shadow: none;
			overflow-y: visible;
			border-radius: 4px;
		}

		.discord-modal-box:focus {
			outline: none;
			border: none;
		}

		.discord-modal-open .discord-modal-box,
		.discord-modal-toggle:checked + .discord-modal .discord-modal-box,
		.discord-modal:target .discord-modal-box,
		.discord-modal[open] .discord-modal-box {
			transform: translate(0, 0px) rotate(0) skew(0) skewY(0) scaleX(1) scaleY(1);
		}

		.discord-modal:not(dialog:not(.discord-modal-open)),
		.discord-modal::backdrop {
			background-color: rgba(0, 0, 0, 0.7);
			animation: modal-pop 0.2s ease-out;
		}

		.discord-modal-light-theme:not(dialog:not(.discord-modal-open)),
		.discord-modal-light-theme::backdrop {
			background-color: rgba(0, 0, 0, 0.54);
			backdrop-filter: blur(0px);
		}

		.discord-modal-root {
			background-color: oklab(0.321088 -0.000220731 -0.00934622);
			border-radius: 4px;
			display: flex;
			flex-direction: column;
			margin: 0 auto;
			pointer-events: all;
			position: relative;
			box-shadow:
				rgba(30, 31, 34, 0.6) 0px 0px 0px 1px,
				rgba(0, 0, 0, 0.2) 0px 2px 10px 0px;
			opacity: 1;
			transform: scale(1);
			width: 440px;
			max-height: 720px;
			min-height: 200px;
		}

		.discord-modal-content-container::-webkit-scrollbar {
			width: 5px;
			background-color: transparent;
		}

		.discord-modal-content-container::-webkit-scrollbar-track {
			background-color: transparent;
		}

		.discord-modal-content-container::-webkit-scrollbar-thumb {
			border-radius: 10px;
			background-color: rgba(0, 0, 0, 0.5);
		}

		.discord-modal-root-light-theme {
			box-shadow:
				0 0 0 1px hsl(210 calc(1 * 9.3%) 78.8% / 0.3),
				0 2px 10px 0 hsl(0 calc(1 * 0%) 0% / 0.1);
			background-color: color-mix(in oklab, hsl(0 calc(1 * 0%) 100% / 1) 100%, black 0%);
		}

		.discord-modal-header-container {
			flex: 0 0 auto;
			border-radius: 4px 4px 0 0;
			transition: box-shadow 0.1s ease-out;
			word-wrap: break-word;
			position: relative;
			padding: 16px;
			z-index: 1;
			overflow: hidden;
			flex-wrap: nowrap;
			justify-content: flex-start;
			align-items: center;
			flex-direction: row;
			display: flex;
		}

		.discord-modal-content-container {
			overflow: hidden auto;
			padding-right: 8px;
			position: relative;
			z-index: 0;
			border-radius: 5px 5px 0 0;
			padding-left: 16px;
			position: relative;
			z-index: 0;
			border-radius: 5px 5px 0 0;
			padding-left: 16px;
		}

		.discord-modal-actions-container {
			flex: 0 0 auto;
			box-shadow: inset 0 1px 0 hsl(220 calc(1 * 6.5%) 18% / 0.6);
			border-radius: 0 0 5px 5px;
			background-color: color-mix(in oklab, hsl(220 calc(1 * 6.5%) 18% / 1) 100%, black 0%);
			position: relative;
			padding: 16px;
			z-index: 1;
			overflow-x: hidden;
			flex-wrap: nowrap;
			justify-content: flex-start;
			align-items: center;
			flex-direction: row-reverse;
			display: flex;
		}

		.discord-modal-actions-container-light-theme {
			box-shadow: inset 0 1px 0 hsl(0 calc(1 * 0%) 97.6% / 0.6);
			background-color: color-mix(in oklab, hsl(220 calc(1 * 13%) 95.5% / 1) 100%, black 0%);
		}

		.discord-modal-avatar {
			margin-right: 0.5em;
			position: relative;
			min-width: 24px;
			width: 24px;
			height: 24px;
			border-radius: 50%;
		}

		.discord-modal-avatar img {
			width: 24px;
			height: 24px;
			border-radius: 50%;
		}

		.discord-modal-title {
			font-size: 24px;
			line-height: 30px;
			color: color-mix(in oklab, hsl(220 calc(1 * 13%) 95.5% / 1) 100%, black 0%);
		}

		.discord-modal-title-light-theme {
			color: color-mix(in oklab, hsl(240 calc(1 * 7.7%) 2.5% / 1) 100%, black 0%);
		}

		.discord-modal-close-button {
			position: absolute;
			top: 16px;
			right: 16px;
			height: 26px;
			padding: 4px;
			transition: opacity.2s ease-in-out;
			opacity: 0.5;
			cursor: pointer;
			border-radius: 3px;
			color: color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%);
			box-sizing: content-box;
			width: auto;
			background: transparent;
			border: 0;
			margin: 0;
			display: flex;
			justify-content: center;
			align-items: center;
			font-size: 14px;
			font-weight: 500;
			line-height: 16px;
			-moz-user-select: none;
			user-select: none;
			outline: 0;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			text-rendering: optimizeLegibility;
		}

		.discord-modal-close-button-light-theme {
			color: color-mix(in oklab, hsl(228 calc(1 * 6%) 32.5% / 1) 100%, black 0%);
		}

		.discord-modal-close-button:hover {
			opacity: 1;
			color: oklab(0.899401 -0.00192499 -0.00481987);
		}

		.discord-modal-close-button-light-theme:hover {
			color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
		}

		.discord-modal-close-button-content {
			background-image: linear-gradient(
				to top,
				transparent,
				transparent 1px,
				transparent 1px,
				transparent calc(1px + 1px),
				transparent calc(1px + 1px)
			);
		}

		.discord-modal-warning-container {
			margin-bottom: 8px;
			background: color-mix(in oklab, hsl(40 calc(1 * 86.4%) 56.9% / 0.1) 100%, hsl(0 0% 0% / 0.1) 0%);
			border: 1px solid color-mix(in oklab, hsl(40 calc(1 * 86.4%) 56.9% / 1) 100%, black 0%);
			color: color-mix(in oklab, hsl(0 calc(1 * 0%) 100% / 1) 100%, black 0%);
			display: flex;
			border-radius: 4px;
			font-weight: 500;
			padding: 8px;
			width: 100%;
			box-sizing: border-box;
		}

		.discord-modal-warning-container-light-theme {
			background: color-mix(in oklab, hsl(38 calc(1 * 78.6%) 38.4% / 0.1) 100%, hsl(0 0% 0% / 0.1) 0%);
			border: color-mix(in oklab, hsl(38 calc(1 * 78.6%) 38.4% / 1) 100%, black 0%);
			color: color-mix(in oklab, hsl(0 calc(1 * 0%) 0% / 1) 100%, black 0%);
		}

		.discord-modal-warning-icon {
			display: flex;
		}

		.discord-modal-warning {
			color: color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
			margin-left: 10px;
			flex: 1;
			align-self: center;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			font-size: 14px;
			line-height: 1.2857142857142858;
			font-weight: 500;
		}

		.discord-modal-warning-light-theme {
			color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
		}

		.discord-modal-warning-icon-svg {
			fill: color-mix(in oklab, hsl(215 calc(1 * 8.8%) 73.3% / 1) 100%, black 0%);
			color: color-mix(in oklab, hsl(40 calc(1 * 86.4%) 56.9% / 1) 100%, black 0%);
			width: 24px;
			height: 24px;
			flex-shrink: 0;
		}

		.discord-modal-warning-icon-svg-light-theme {
			color: color-mix(in oklab, hsl(38 calc(1 * 78.6%) 38.4% / 1) 100%, black 0%);
			fill: none;
		}

		.discord-modal-warning-icon-svg-light-theme > path {
			fill: color-mix(in oklab, hsl(228 calc(1 * 6%) 32.5% / 1) 100%, black 0%);
		}

		.discord-modal-warning-author {
			font-weight: 600;
		}

		.discord-modal-button {
			align-items: center;
			background: none;
			border-radius: 3px;
			border: none;
			box-sizing: border-box;
			color: hsl(0 calc(1 * 0%) 100% / 1);
			display: flex;
			font-size: 14px;
			font-weight: 500;
			height: 38px;
			justify-content: center;
			line-height: 16px;
			min-height: 38px;
			min-width: 96px;
			padding: 2px 16px;
			position: relative;
			-moz-user-select: none;
			user-select: none;
			width: auto;
			cursor: pointer;
		}

		.discord-modal-button-submit {
			background-color: hsl(235 calc(1 * 85.6%) 64.7% / 1);
			transition:
				background-color 170ms ease,
				color 170ms ease;
		}

		.discord-modal-button-submit:hover {
			background-color: hsl(235 calc(1 * 51.4%) 52.4% / 1);
		}

		.discord-modal-button-submit:active {
			background-color: hsl(235 calc(1 * 46.7%) 44.1% / 1);
		}

		.discord-modal-button-cancel-light-theme {
			color: hsl(223 calc(1 * 5.8%) 52.9% / 1);
		}

		.discord-modal-button-cancel:hover > .discord-modal-button-content {
			--button--underline-color: hsl(0 calc(1 * 0%) 100% / 1);
		}

		.discord-modal-button-cancel-light-theme:hover > .discord-modal-button-content-light-theme {
			--button--underline-color: hsl(223 calc(1 * 5.8%) 52.9% / 1);
		}

		.discord-modal-button-content {
			--button--underline-color: transparent;
			margin: 0 auto;
			white-space: nowrap;
			text-overflow: ellipsis;
			overflow: hidden;
			background-image: linear-gradient(
				to top,
				transparent,
				transparent 1px,
				var(--button--underline-color) 1px,
				var(--button--underline-color) calc(1px + 1px),
				transparent calc(1px + 1px)
			);
		}

		.discord-modal-slot-input-text {
			padding-right: 8px;
			padding-left: 20px;
			position: sticky;
			z-index: 3;
		}
	`;#e=je(this,n,void 0);get profile(){return this.#e}set profile(ee){this.#e=ee}#t=(je(this,h),je(this,m,"User"));get author(){return this.#t}set author(ee){this.#t=ee}#i=(je(this,o),je(this,_,void 0));get avatar(){return this.#i}set avatar(ee){this.#i=ee}#s=(je(this,f),je(this,c,void 0));get modalId(){return this.#s}set modalId(ee){this.#s=ee}#a=(je(this,l),je(this,D,void 0));get modalTitle(){return this.#a}set modalTitle(ee){this.#a=ee}#r=(je(this,H),je(this,x,void 0));get submitForm(){return this.#r}set submitForm(ee){this.#r=ee}#o=(je(this,y),je(this,I,void 0));get closeForm(){return this.#o}set closeForm(ee){this.#o=ee}#l=(je(this,k),je(this,R,!1));get lightTheme(){return this.#l}set lightTheme(ee){this.#l=ee}#n=(je(this,ae),je(this,W,void 0));get originalBodyOverflow(){return this.#n}set originalBodyOverflow(ee){this.#n=ee}dialogRef=(je(this,E),_t());handleClickCloseIcon(){if(this.dialogRef.value)this.dialogRef.value.close()}handleFormSubmit(ee){ee.preventDefault(),ee.stopPropagation();let G=this.shadowRoot?.querySelector("slot")?.assignedElements()??[];for(let ne of G)if(ne instanceof Ls){let B=ne.shadowRoot,w=B?.querySelector("input")??B?.querySelector("textarea");if(w?.attributes.getNamedItem("required")&&!w.value){let T=B?.querySelector("div.discord-text-input-message-needed-input");if(T instanceof HTMLDivElement&&!T.style.display)T.style.display="flex",globalThis.setTimeout(()=>{T.style.opacity="1"},1);return}if(w instanceof HTMLTextAreaElement&&w.value.length<Number(w.attributes.getNamedItem("minlength")?.value)&&w.value.length>0||w instanceof HTMLTextAreaElement&&w.value.length<Number(w.attributes.getNamedItem("minlength")?.value)&&w?.attributes.getNamedItem("required")){let T=B?.querySelector("div.discord-text-input-message-needed-min-length");if(T instanceof HTMLDivElement&&!T.style.display)T.style.display="flex",ne.hasWarning=!0,globalThis.setTimeout(()=>{T.style.opacity="1"},1);return}}this.submitForm?.(),this.handleClickCloseIcon()}onCloseDialog(){globalThis.document.body.style.overflow=this.originalBodyOverflow??"scroll";let ee=this.shadowRoot?.querySelector("div.discord-modal-box");if(ee instanceof HTMLDivElement)ee.style.display="none";let G=this.shadowRoot?.querySelector("slot")?.assignedElements()??[];for(let ne of G)if(ne instanceof Ls){ne.resetState();let B=ne.shadowRoot,w=B?.querySelector("div.discord-text-input-message-needed-input"),T=B?.querySelector("div.discord-text-input-message-needed-min-length");if(w instanceof HTMLDivElement&&w.style.display)w.style.display="",w.style.opacity="0";if(T instanceof HTMLDivElement&&T.style.display)T.style.display="",T.style.opacity="0"}this.closeForm?.()}render(){let ee={author:this.author},G=this.profile!==void 0&&Reflect.get(it,this.profile)||{},ne={...ee,...G,avatar:this.resolveAvatar(G.avatar??this.avatar)};return g`
			<dialog
				${We(this.dialogRef)}
				id="${Q(this.modalId)}"
				class=${ue({"discord-modal":!0,"discord-modal-light-theme":this.lightTheme})}
				@close=${this.onCloseDialog}
			>
				<div class="discord-modal-box">
					<form @submit=${this.handleFormSubmit}>
						<div aria-labelledby="discord-modal-title" role="dialog" tabindex="-1" aria-modal="true">
							<div class=${ue({"discord-modal-root":!0,"discord-modal-root-light-theme":this.lightTheme})}>
								<div class="discord-modal-header-container">
									<div class="discord-modal-avatar">
										<img src="${Q(ne.avatar)}" alt="${Q(ne.author)}" />
									</div>
									<div
										id="discord-modal-title"
										class=${ue({"discord-modal-title":!0,"discord-modal-title-light-theme":this.lightTheme})}
									>
										${this.modalTitle}
									</div>
									<button
										aria-label="Close"
										@click=${this.handleClickCloseIcon}
										type="button"
										class=${ue({"discord-modal-close-button":!0,"discord-modal-close-button-light-theme":this.lightTheme})}
									>
										<div class="discord-modal-close-button-content">${Ea()}</div>
									</button>
								</div>
								<div
									class=${ue({"discord-modal-content-container":!0,"discord-modal-content-container-light-theme":this.lightTheme})}
								>
									<div class="discord-modal-warning-container">
										<div class="discord-modal-warning-icon">
											${$a({class:"discord-modal-warning-icon-svg"+(this.lightTheme?" discord-modal-warning-icon-svg-light-theme":"")})}
										</div>
										<div
											class=${ue({"discord-modal-warning":!0,"discord-modal-warning-light-theme":this.lightTheme})}
										>
											This form will be submitted to <strong class="discord-modal-warning-author">${ne.author}</strong>. Do
											not share passwords or other sensitive information.
										</div>
									</div>
									<div
										aria-hidden="true"
										style="position: absolute; pointer-events: none; min-height: 0px; min-width: 1px; flex: 0 0 auto; height: 0px;"
									></div>
								</div>
								<div class="discord-modal-slot-input-text">
									<slot></slot>
								</div>
								<div
									class=${ue({"discord-modal-actions-container":!0,"discord-modal-actions-container-light-theme":this.lightTheme})}
								>
									<button type="submit" class="discord-modal-button discord-modal-button-submit">
										<div class="discord-modal-button-content">Submit</div>
									</button>
									<button
										type="button"
										class=${ue({"discord-modal-button":!0,"discord-modal-button-cancel":!0,"discord-modal-button-cancel-light-theme":this.lightTheme})}
										@click=${this.handleClickCloseIcon}
									>
										<div
											class=${ue({"discord-modal-button-content":!0,"discord-modal-button-content-light-theme":this.lightTheme})}
										>
											Cancel
										</div>
									</button>
								</div>
							</div>
						</div>
					</form>
				</div>
			</dialog>
		`}resolveAvatar(ee){return ee===void 0?He.default:He[ee]??ee??He.default}static{je(e,s)}};return oe=e})();var Da=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Zi=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Dn=(()=>{let t=[Z("discord-ordered-list")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[];var r=class extends a{static{e=this}static{let _=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Number,reflect:!0})],v=[Se()],Da(this,null,u,{kind:"accessor",name:"start",static:!1,private:!1,access:{has:(f)=>("start"in f),get:(f)=>f.start,set:(f,p)=>{f.start=p}},metadata:_},n,h),Da(this,null,v,{kind:"accessor",name:"startLength",static:!1,private:!1,access:{has:(f)=>("startLength"in f),get:(f)=>f.startLength,set:(f,p)=>{f.startLength=p}},metadata:_},m,o),Da(null,i={value:e},t,{kind:"class",name:e.name,metadata:_},null,s),r=e=i.value,_)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:_})}static styles=F`
		:host > ol {
			list-style-image: initial;
			list-style-type: decimal;
			list-style-position: outside;
			margin-bottom: 0px;
			margin-top: 4px;
			margin-right: 0px;
			margin-left: calc(0.4em + 0.6em * var(--totalCharacters));
			padding: 0px;
		}
	`;#e=Zi(this,n,1);get start(){return this.#e}set start(_){this.#e=_}#t=(Zi(this,h),Zi(this,m,1));get startLength(){return this.#t}set startLength(_){this.#t=_}checkChildren(){if(!Array.from(this.children).every((f)=>{let p=f.tagName.toLowerCase();return p==="discord-list-item"||p==="discord-unordered-list"||p==="discord-ordered-list"}))throw new Ve("All direct children inside of a <discord-ordered-list> components must be one of <discord-unordered-list>, <discord-ordered-list>, or <discord-list-item>.")}willUpdate(){let _=Array.from(this.children).filter((p)=>p.tagName.toLowerCase()==="discord-list-item").length,f=this.start+_;this.startLength=f.toString().length}render(){return this.checkChildren(),g`<ol start=${this.start} style="--totalCharacters:${this.startLength}">
			<slot></slot>
		</ol>`}constructor(){super(...arguments);Zi(this,o)}static{Zi(e,s)}};return r=e})();var zt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ie=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ja=pt("multiple-answers"),Sa=pt("ended"),Ha=pt("voted"),Va=pt("show-votes"),jn=(()=>{let t=[Z("discord-poll")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[];var fe=class extends a{static{e=this}static{let W=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:String,attribute:"question",reflect:!0})],v=[b({type:String,attribute:"time-end",reflect:!0})],r=[ft({context:Sa}),b({type:Boolean,attribute:"ended",reflect:!0})],p=[ft({context:ja}),b({type:Boolean,reflect:!0,attribute:"multiple-answers"})],d=[ft({context:Ha}),b({type:Boolean,reflect:!0,attribute:"voted"})],J=[ft({context:Va}),b({type:Boolean,reflect:!0,attribute:"show-results"})],L=[se({context:Pe}),b({type:Boolean,reflect:!0,attribute:"compact-mode"})],C=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],zt(this,null,u,{kind:"accessor",name:"question",static:!1,private:!1,access:{has:(E)=>("question"in E),get:(E)=>E.question,set:(E,oe)=>{E.question=oe}},metadata:W},n,h),zt(this,null,v,{kind:"accessor",name:"timeEnd",static:!1,private:!1,access:{has:(E)=>("timeEnd"in E),get:(E)=>E.timeEnd,set:(E,oe)=>{E.timeEnd=oe}},metadata:W},m,o),zt(this,null,r,{kind:"accessor",name:"pollEnded",static:!1,private:!1,access:{has:(E)=>("pollEnded"in E),get:(E)=>E.pollEnded,set:(E,oe)=>{E.pollEnded=oe}},metadata:W},_,f),zt(this,null,p,{kind:"accessor",name:"multipleAnswers",static:!1,private:!1,access:{has:(E)=>("multipleAnswers"in E),get:(E)=>E.multipleAnswers,set:(E,oe)=>{E.multipleAnswers=oe}},metadata:W},c,l),zt(this,null,d,{kind:"accessor",name:"pollVoted",static:!1,private:!1,access:{has:(E)=>("pollVoted"in E),get:(E)=>E.pollVoted,set:(E,oe)=>{E.pollVoted=oe}},metadata:W},D,H),zt(this,null,J,{kind:"accessor",name:"showResults",static:!1,private:!1,access:{has:(E)=>("showResults"in E),get:(E)=>E.showResults,set:(E,oe)=>{E.showResults=oe}},metadata:W},x,y),zt(this,null,L,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(E)=>("compactMode"in E),get:(E)=>E.compactMode,set:(E,oe)=>{E.compactMode=oe}},metadata:W},I,k),zt(this,null,C,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(E)=>("lightTheme"in E),get:(E)=>E.lightTheme,set:(E,oe)=>{E.lightTheme=oe}},metadata:W},R,ae),zt(null,i={value:e},t,{kind:"class",name:e.name,metadata:W},null,s),fe=e=i.value,W)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:W})}static styles=F`
		:host {
			display: flex;
			flex-direction: column;
			background-color: color-mix(in oklab, hsl(220 calc(1 * 6.5%) 18% / 1) 100%, black 0%);
			border-radius: 8px;
			padding: 16px;
			width: 100%;
			max-width: 472px;
			min-width: 302px;
			box-sizing: border-box;
			position: relative;
			overflow: hidden;
		}

		:host([light-theme]) {
			border: 1px solid color-mix(in oklab, hsl(0 calc(1 * 0%) 0% / 0.08) 100%, hsl(0 0% 0% / 0.08) 0%);
			background-color: color-mix(in oklab, hsl(0 calc(1 * 0%) 100% / 1) 100%, black 0%) !important;
		}

		:host([light-theme]) * {
			color: black;
		}

		.discord-poll-question {
			color: color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
			margin: 0;
			font-size: 1rem;
			word-break: break-word;
			line-height: 1.25;
			font-weight: 500;
		}

		.discord-poll-select {
			font-size: 0.875rem;
			grid-area: prompt;
			color: color-mix(in oklab, hsl(214 calc(1 * 8.1%) 61.2% / 1) 100%, black 0%) !important;
		}

		.discord-poll-answers {
			display: grid;
			grid-template-columns: 1fr;
			grid-auto-rows: 1fr;
			grid-gap: 8px;
			gap: 8px;
			margin: 8px 0 16px;
		}

		.discord-poll-footer {
			display: flex;
			align-items: center;
			justify-content: space-between;
		}

		.discord-poll-footer-votes-time {
			display: flex;
			align-items: center;
			color: color-mix(in oklab, hsl(214 calc(1 * 8.1%) 61.2% / 1) 100%, black 0%);
			font-size: 0.875rem;
			line-height: 1.2857142857142858;
			font-weight: 400;
		}

		.discord-poll-footer-time::before {
			content: '∙';
			margin: 0px 0.5rem;
			font-weight: 800;
		}

		.discord-poll-footer-time {
			display: flex;
			align-items: center;
		}

		.discord-poll-footer-hover:hover {
			color: #fff;
			text-decoration: underline;
			cursor: pointer;
		}

		:host([light-theme]) .discord-poll-footer-hover:hover {
			color: black;
			text-decoration: underline;
			cursor: pointer;
		}

		:host([light-theme]) .discord-poll-color-show-results {
			color: black !important;
		}

		.discord-poll-color-show-results {
			color: #fff !important;
			font-size: 0.875rem;
			font-weight: 600;
		}

		.discord-poll-result-vote {
			display: flex;
			align-items: center;
			gap: 15px;
		}

		:host .discord-poll-button-vote {
			cursor: pointer;
			background-color: hsl(235 calc(1 * 85.6%) 64.7% / 1) !important;
			color: hsl(0 calc(1 * 0%) 100% / 1) !important;
			padding: 9px 16px;
			border: none;
			border-radius: 3px;
			font-weight: 600;
		}

		:host .discord-poll-button-remove-vote {
			cursor: pointer;
			background-color: color-mix(in oklab, hsl(228 calc(1 * 6.7%) 14.7% / 1) 100%, black 0%) !important;
			color: color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%) !important;
			padding: 9px 16px;
			border: none;
			border-radius: 3px;
			font-weight: 600;
		}

		:host([light-theme]) button * {
			color: white !important;
		}

		:host .discord-poll-button-vote-disabled {
			cursor: no-drop;
			opacity: 0.5;
		}
	`;#e=Ie(this,n,void 0);get question(){return this.#e}set question(W){this.#e=W}#t=(Ie(this,h),Ie(this,m,"24h"));get timeEnd(){return this.#t}set timeEnd(W){this.#t=W}#i=(Ie(this,o),Ie(this,_,!1));get pollEnded(){return this.#i}set pollEnded(W){this.#i=W}#s=(Ie(this,f),Ie(this,c,!1));get multipleAnswers(){return this.#s}set multipleAnswers(W){this.#s=W}#a=(Ie(this,l),Ie(this,D,!1));get pollVoted(){return this.#a}set pollVoted(W){this.#a=W}#r=(Ie(this,H),Ie(this,x,!1));get showResults(){return this.#r}set showResults(W){this.#r=W}#o=(Ie(this,y),Ie(this,I,!1));get compactMode(){return this.#o}set compactMode(W){this.#o=W}#l=(Ie(this,k),Ie(this,R,!1));get lightTheme(){return this.#l}set lightTheme(W){this.#l=W}#n=(Ie(this,ae),!1);get selected(){return this.#n}set selected(W){this.#n=W}#c=0;get totVotes(){return this.#c}set totVotes(W){this.#c=W}connectedCallback(){super.connectedCallback();let W=this.parentElement?.querySelectorAll("discord-poll-answer");if(W)for(let E=0;E<W?.length;E++){if(W[E].attributes.getNamedItem("selected"))this.selected=!0;this.totVotes+=W[E].attributes.getNamedItem("votes")?.nodeValue?Number(W[E].attributes.getNamedItem("votes")?.nodeValue):0}}render(){let W=this.multipleAnswers?"Select one or more answers":"Select one answer";return g`<div>
			<h4 class="discord-poll-question">${this.question}</h4>
			<div class="discord-poll-select">${W}</div>
			<div class="discord-poll-answers">
				<slot></slot>
			</div>
			<div class="discord-poll-footer">
				<div class="discord-poll-footer-votes-time">
					<span class="discord-poll-footer-hover">${this.totVotes} votes</span>
					<div class="discord-poll-footer-time">${this.pollEnded?"Poll closed":`${this.timeEnd} left`}</div>
				</div>
				${P(!this.pollEnded&&!this.pollVoted&&!this.showResults,()=>g`<div class="discord-poll-result-vote">
							<div class="discord-poll-footer-hover discord-poll-color-show-results">Show results</div>
							<button
								type="button"
								class="${ue({"discord-poll-button-vote":!0,"discord-poll-button-vote-disabled":!this.selected})}"
							>
								<div>Vote</div>
							</button>
						</div>`)}
				${P(!this.pollEnded&&this.pollVoted||this.showResults,()=>g`
						<button type="button" class="discord-poll-button-remove-vote">
							<div>${!this.pollEnded&&this.pollVoted?"Remove vote":"Go back to vote"}</div>
						</button>
					`)}
			</div>
		</div> `}static{Ie(e,s)}};return fe=e})();var Me=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Xe=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Sn=(()=>{let t=[Z("discord-poll-answer")],i,s=[],e,a=q,u=[],n,h=[],v=[],m,o=[],r=[],_,f=[],p=[],c,l=[],d=[],D,H=[],J=[],x,y=[],L=[],I,k=[],C=[],R,ae=[],fe=[],W,E=[],oe=[],ee,G=[],ne=[],B;var w=class extends a{static{e=this}static{let T=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(n=[b({type:String,attribute:"emoji",reflect:!0})],m=[b({type:String,attribute:"answer",reflect:!0})],_=[b({type:Number,attribute:"votes",reflect:!0})],c=[b({type:Boolean,attribute:"selected",reflect:!0})],D=[se({context:Pe})],x=[se({context:ja})],I=[se({context:Sa})],R=[se({context:Ha})],W=[se({context:Va})],ee=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],B=[rs({once:!1,capture:!0,passive:!0})],Xe(this,null,n,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(A)=>("emoji"in A),get:(A)=>A.emoji,set:(A,de)=>{A.emoji=de}},metadata:T},h,v),Xe(this,null,m,{kind:"accessor",name:"answer",static:!1,private:!1,access:{has:(A)=>("answer"in A),get:(A)=>A.answer,set:(A,de)=>{A.answer=de}},metadata:T},o,r),Xe(this,null,_,{kind:"accessor",name:"votes",static:!1,private:!1,access:{has:(A)=>("votes"in A),get:(A)=>A.votes,set:(A,de)=>{A.votes=de}},metadata:T},f,p),Xe(this,null,c,{kind:"accessor",name:"selected",static:!1,private:!1,access:{has:(A)=>("selected"in A),get:(A)=>A.selected,set:(A,de)=>{A.selected=de}},metadata:T},l,d),Xe(this,null,D,{kind:"accessor",name:"compactMode",static:!1,private:!1,access:{has:(A)=>("compactMode"in A),get:(A)=>A.compactMode,set:(A,de)=>{A.compactMode=de}},metadata:T},H,J),Xe(this,null,x,{kind:"accessor",name:"multipleAnswers",static:!1,private:!1,access:{has:(A)=>("multipleAnswers"in A),get:(A)=>A.multipleAnswers,set:(A,de)=>{A.multipleAnswers=de}},metadata:T},y,L),Xe(this,null,I,{kind:"accessor",name:"pollEnded",static:!1,private:!1,access:{has:(A)=>("pollEnded"in A),get:(A)=>A.pollEnded,set:(A,de)=>{A.pollEnded=de}},metadata:T},k,C),Xe(this,null,R,{kind:"accessor",name:"pollVoted",static:!1,private:!1,access:{has:(A)=>("pollVoted"in A),get:(A)=>A.pollVoted,set:(A,de)=>{A.pollVoted=de}},metadata:T},ae,fe),Xe(this,null,W,{kind:"accessor",name:"showResult",static:!1,private:!1,access:{has:(A)=>("showResult"in A),get:(A)=>A.showResult,set:(A,de)=>{A.showResult=de}},metadata:T},E,oe),Xe(this,null,ee,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(A)=>("lightTheme"in A),get:(A)=>A.lightTheme,set:(A,de)=>{A.lightTheme=de}},metadata:T},G,ne),Xe(this,null,B,{kind:"method",name:"_onClick",static:!1,private:!1,access:{has:(A)=>("_onClick"in A),get:(A)=>A._onClick},metadata:T},null,u),Xe(null,i={value:e},t,{kind:"class",name:e.name,metadata:T},null,s),w=e=i.value,T)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:T})}static styles=F`
		.discord-answer-container {
			display: flex;
			cursor: pointer;
		}

		.discord-answer-emoji {
			width: 24px;
			height: 24px;
			margin-right: 2px;
			border-radius: 3px;
		}

		.discord-checkbox-div-multiple-answer {
			flex-shrink: 0;
			width: 20px;
			height: 20px;
			box-sizing: border-box;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 3px;
			background-color: transparent;
			border: 2px solid color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
		}

		.discord-checkbox-div-multiple-answer-selected {
			width: 20px;
			height: 20px;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 3px;
			background-color: hsl(235 calc(1 * 85.6%) 64.7% / 1);
		}

		.discord-checkbox-div-answer-selected-ended-winner {
			width: 24px;
			height: 24px;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 99px;
			background-color: seagreen;
		}

		.discord-checkbox-div-answer-selected-ended-no-winner {
			width: 24px;
			height: 24px;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 99px;
			background-color: white;
			color: black !important;
		}

		.discord-checkbox-div-answer-selected-voted {
			width: 24px;
			height: 24px;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 99px;
			background-color: hsl(235 calc(1 * 85.6%) 64.7% / 1);
		}

		.discord-checkbox-div-answer {
			flex-shrink: 0;
			width: 20px;
			height: 20px;
			box-sizing: border-box;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 99px;
			background-color: transparent;
			border: 2px solid color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
		}

		.discord-checkbox-div-answer-selected {
			margin: 2px;
			width: 10px;
			height: 10px;
			box-sizing: border-box;
			display: flex;
			align-items: center;
			justify-content: center;
			border-radius: 99px;
			border: 2px solid transparent;
			background-color: color-mix(in oklab, hsl(235 calc(1 * 86.1%) 77.5% / 1) 100%, black 0%);
		}

		.discord-answer-hidden {
			display: none;
		}

		.discord-answer-flex {
			display: flex;
			align-items: center;
			gap: 8px;
		}

		.discord-answer-selected {
			outline: 1px solid color-mix(in oklab, hsl(235 calc(1 * 86.1%) 77.5% / 1) 100%, black 0%) !important;
		}

		.discord-answer-selected-ended {
			outline: 1px solid hsl(145 calc(1 * 65%) 39.2% / 1) !important;
		}

		.discord-answer {
			position: relative;
			display: flex;
			align-items: center;
			justify-content: space-between;
			width: 100%;
			min-height: 50px;
			padding: 8px 16px;
			box-sizing: border-box;
			background-color: color-mix(in oklab, hsl(228 calc(1 * 6%) 32.5% / 0.3) 100%, hsl(0 0% 0% / 0.3) 0%);
			border-radius: 8px;
			color: color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
			word-break: break-word;
			overflow: hidden;
			outline: 1px solid transparent;
			z-index: 1;
			transition:
				background-color 170ms ease,
				outline-color 170ms ease;
		}

		:host([light-theme]) .discord-answer {
			background-color: color-mix(in oklab, hsl(223 calc(1 * 5.8%) 52.9% / 0.08) 100%, hsl(0 0% 0% / 0.08) 0%) !important;
		}

		:host([light-theme]) .discord-background-color-default {
			background-color: color-mix(in oklab, hsl(223 calc(1 * 5.8%) 52.9% / 0.2) 100%, hsl(0 0% 0% / 0.2) 0%) !important;
		}

		:host([light-theme]) .discord-awnswer-title,
		:host([light-theme]) .discord-quantity-votes,
		:host([light-theme]) .discord-percentage-votes {
			color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%) !important;
		}

		:host([light-theme]) .discord-checkbox-div-answer,
		:host([light-theme]) .discord-checkbox-div-multiple-answer {
			border-color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%) !important;
		}

		:host([light-theme]) .discord-checkbox-div-answer-selected-ended-no-winner {
			background-color: color-mix(in oklab, hsl(223 calc(1 * 6.7%) 20.6% / 1) 100%, black 0%);
			color: white !important;
		}

		.discord-answer-no-margin {
			margin: 0;
		}

		.discord-quantity-votes:hover {
			cursor: pointer;
			text-decoration: underline;
		}

		.discord-answer-backdround-color {
			content: '';
			position: absolute;
			height: 100%;
			left: 0;
			z-index: -1;
		}

		.discord-background-color-winner {
			background-color: color-mix(in oklab, hsl(145 calc(1 * 65%) 39.2% / 0.2) 100%, hsl(0 0% 0% / 0.2) 0%);
		}

		.discord-background-color-default {
			background-color: color-mix(in oklab, hsl(228 calc(1 * 6%) 32.5% / 0.48) 100%, hsl(0 0% 0% / 0.48) 0%);
		}

		.discord-background-color-selected {
			background-color: color-mix(in oklab, hsl(235 calc(1 * 85.6%) 64.7% / 0.2) 100%, hsl(0 0% 0% / 0.2) 0%);
		}
	`;#e=(Me(this,u),Me(this,h,void 0));get emoji(){return this.#e}set emoji(T){this.#e=T}#t=(Me(this,v),Me(this,o,void 0));get answer(){return this.#t}set answer(T){this.#t=T}#i=(Me(this,r),Me(this,f,0));get votes(){return this.#i}set votes(T){this.#i=T}#s=(Me(this,p),Me(this,l,!1));get selected(){return this.#s}set selected(T){this.#s=T}#a=(Me(this,d),Me(this,H,!1));get compactMode(){return this.#a}set compactMode(T){this.#a=T}#r=(Me(this,J),Me(this,y,!1));get multipleAnswers(){return this.#r}set multipleAnswers(T){this.#r=T}#o=(Me(this,L),Me(this,k,!1));get pollEnded(){return this.#o}set pollEnded(T){this.#o=T}#l=(Me(this,C),Me(this,ae,!1));get pollVoted(){return this.#l}set pollVoted(T){this.#l=T}#n=(Me(this,fe),Me(this,E,!1));get showResult(){return this.#n}set showResult(T){this.#n=T}#c=(Me(this,oe),Me(this,G,!1));get lightTheme(){return this.#c}set lightTheme(T){this.#c=T}#h=(Me(this,ne),0);get totalVotesPoll(){return this.#h}set totalVotesPoll(T){this.#h=T}#d;get percentageVoted(){return this.#d}set percentageVoted(T){this.#d=T}#m=[];get arrayAnswers(){return this.#m}set arrayAnswers(T){this.#m=T}#p=[];get winners(){return this.#p}set winners(T){this.#p=T}connectedCallback(){super.connectedCallback();let T=this.parentElement?.getElementsByTagName("discord-poll-answer");if(T)for(let A=0;A<T?.length;A++){let de=T[A].attributes.getNamedItem("votes")?Number(T[A].attributes.getNamedItem("votes")?.nodeValue):0;this.arrayAnswers.push({answer:T[A].attributes.getNamedItem("answer")?.nodeValue,value:de}),this.arrayAnswers=this.arrayAnswers.toSorted((ke,N)=>N.value-ke.value),this.totalVotesPoll+=de}for(let A=0;A<this.arrayAnswers?.length;A++){if(!this.winners.includes(this.arrayAnswers[A].answer))this.winners.push(this.arrayAnswers[A].answer);if(this.arrayAnswers[A+1])if(this.arrayAnswers[A].value===this.arrayAnswers[A+1].value){if(!this.winners.includes(this.arrayAnswers[A+1].answer))this.winners.push(this.arrayAnswers[A+1].answer)}else break}if(this.parentElement?.getAttribute("multiple-answers")!==""){let A=0;if(T){for(let de of T)if(de.selected)A++}if(A>1)throw new Ve("<discord-poll> single vote was selected more than 1 answer")}this.percentageVoted=this.votes/this.totalVotesPoll*100}render(){return this.percentageVoted=this.percentageVoted.toPrecision(3).split(".")[1]==="0"?Number(this.percentageVoted.toPrecision(3).split(".")[0]):Number(this.percentageVoted.toPrecision(3)),g`
			<label>
				<div class="${ue({"discord-answer-container":!this.pollVoted&&!this.pollEnded&&!this.showResult})}">
					<div
						class="${ue({"discord-answer":!0,"discord-answer-selected":this.selected&&!this.pollEnded&&!this.showResult,"discord-answer-selected-ended":this.pollEnded&&this.winners.includes(this.answer)})}"
					>
						<div
							class=${ue({"discord-answer-backdround-color":!0,"discord-background-color-selected":!this.pollEnded&&this.selected&&this.pollVoted,"discord-background-color-winner":this.pollEnded&&this.winners.includes(this.answer),"discord-background-color-default":this.pollEnded&&!this.winners.includes(this.answer)||!this.pollEnded&&!this.selected&&this.pollVoted||this.showResult})}
							style="width:${this.percentageVoted}%;"
						></div>
						<div class="discord-answer-flex">
							${P(this.emoji,()=>g`<img class="discord-answer-emoji" src="${this.emoji}" alt="emoji" />`)}
							<div class="discord-awnswer-title">${this.answer}</div>
						</div>
						<div class="discord-answer-flex">
							${P(this.pollVoted||this.pollEnded||this.showResult,()=>g`<h5 class="discord-answer-no-margin discord-quantity-votes">
										${this.votes} ${this.votes>1||this.votes===0?"votes":"vote"}
									</h5>`)}
							${P(this.pollVoted||this.pollEnded||this.showResult,()=>g`<h4 class="discord-answer-no-margin discord-percentage-votes">${this.percentageVoted}%</h4>`)}
							${P(this.selected&&!this.showResult,()=>P(this.multipleAnswers,()=>P(this.pollEnded,()=>P(this.winners.includes(this.answer),()=>g`<div class="discord-checkbox-div-answer-selected-ended-winner">
																${$e({style:"width:24px;height:24px;"})}
															</div>`,()=>g`<div class="discord-checkbox-div-answer-selected-ended-no-winner">
																${$e({style:"width:24px;height:24px;"})}
															</div>`),()=>P(!this.pollVoted,()=>g`<div class="discord-checkbox-div-multiple-answer-selected">
																${$e({style:"width:24px;height:24px;"})}
															</div>`,()=>g`<div class="discord-checkbox-div-answer-selected-voted">
																${$e({style:"width:24px;height:24px;"})}
															</div>`)),()=>P(this.pollEnded,()=>g`<div class="discord-checkbox-div-answer-selected-ended-winner">
														${$e({style:"width:24px;height:24px;"})}
													</div>`,()=>P(!this.pollVoted,()=>g`
															<div class="discord-checkbox-div-answer">
																<div class="discord-checkbox-div-answer-selected"></div>
															</div>
														`,()=>g`<div class="discord-checkbox-div-answer-selected-voted">
																${$e({style:"width:24px;height:24px;"})}
															</div>`))),()=>P(!this.pollEnded&&!this.pollVoted&&!this.showResult,()=>g`<div
												class="${ue({"discord-checkbox-div-multiple-answer":this.multipleAnswers,"discord-checkbox-div-answer":!this.multipleAnswers})}"
											></div>`))}
						</div>
					</div>
					<span class="discord-answer-hidden"><input type="checkbox" @click=${()=>this._onClick()} /></span>
				</div>
			</label>
		`}_onClick(){if(this.pollEnded||this.pollVoted)return;let T=this.parentElement,A=T?.shadowRoot?.querySelector("button.discord-poll-button-vote"),de=T?.getElementsByTagName("discord-poll-answer");if(this.selected){if(this.selected=!1,A){if(T?.getAttribute("multiple-answers")===""){let ke=0;if(de){for(let N of de)if(N.selected)ke++}if(ke>0){A.className="discord-poll-button-vote";return}}A.className="discord-poll-button-vote discord-poll-button-vote-disabled"}return}if(T?.getAttribute("multiple-answers")!==""&&de)for(let ke of de)ke.selected=!1;if(A)A.className="discord-poll-button-vote";this.selected=!0}static{Me(e,s)}};return w=e})();var Fr=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},La=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Hn=(()=>{let t=[Z("discord-pre")],i,s=[],e,a=q,u,n=[],h=[];var v=class extends a{static{e=this}static{let m=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean,reflect:!0})],Fr(this,null,u,{kind:"accessor",name:"embed",static:!1,private:!1,access:{has:(o)=>("embed"in o),get:(o)=>o.embed,set:(o,r)=>{o.embed=r}},metadata:m},n,h),Fr(null,i={value:e},t,{kind:"class",name:e.name,metadata:m},null,s),v=e=i.value,m)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:m})}static styles=F`
		:host pre {
			border-radius: 4px;
			padding: 0;
			font-size: 0.75rem;
			line-height: 1rem;
			margin-top: 6px;
			white-space: pre-wrap;
			background-clip: border-box;
			width: 90%;
			border: none;
		}

		:host([embed]) pre {
			margin: 0;
			margin-top: 6px;
			width: 100%;
		}
	`;#e=La(this,n,!1);get embed(){return this.#e}set embed(m){this.#e=m}render(){return g`<pre><slot></slot
		></pre>`}constructor(){super(...arguments);La(this,h)}static{La(e,s)}};return v=e})();var qr=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ia=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Vn=(()=>{let t=[Z("discord-quote")],i,s=[],e,a=q,u,n=[],h=[];var v=class extends a{static{e=this}static{let m=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],qr(this,null,u,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(o)=>("lightTheme"in o),get:(o)=>o.lightTheme,set:(o,r)=>{o.lightTheme=r}},metadata:m},n,h),qr(null,i={value:e},t,{kind:"class",name:e.name,metadata:m},null,s),v=e=i.value,m)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:m})}static styles=F`
		:host {
			display: flex;
		}

		.discord-quote-divider {
			background-color: #4f545c;
			border-radius: 4px;
			font-size: 0.9em;
			font-style: normal;
			font-weight: 400;
			margin: 0;
			padding: 0;
			width: 4px;
		}

		:host([light-theme]) .discord-quote-divider {
			background-color: #c4c9ce;
		}

		blockquote {
			margin-block-end: unset;
			margin-block-start: unset;
			margin-inline-end: unset;
			margin-inline-start: unset;
			padding: 0 8px 0 12px;
		}
	`;#e=Ia(this,n,!1);get lightTheme(){return this.#e}set lightTheme(m){this.#e=m}render(){return g`
			<div class="discord-quote-divider"></div>
			<!-- display: inline -->
			<blockquote><slot></slot></blockquote>
		`}constructor(){super(...arguments);Ia(this,h)}static{Ia(e,s)}};return v=e})();var Xt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ge=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Ln=(()=>{let t=[Z("discord-reaction")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[];var L=class extends a{static{e=this}static{let I=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b({type:Number})],p=[b({type:Boolean,reflect:!0})],d=[b({type:Boolean})],J=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Xt(this,null,u,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(k)=>("emoji"in k),get:(k)=>k.emoji,set:(k,C)=>{k.emoji=C}},metadata:I},n,h),Xt(this,null,v,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(k)=>("name"in k),get:(k)=>k.name,set:(k,C)=>{k.name=C}},metadata:I},m,o),Xt(this,null,r,{kind:"accessor",name:"count",static:!1,private:!1,access:{has:(k)=>("count"in k),get:(k)=>k.count,set:(k,C)=>{k.count=C}},metadata:I},_,f),Xt(this,null,p,{kind:"accessor",name:"reacted",static:!1,private:!1,access:{has:(k)=>("reacted"in k),get:(k)=>k.reacted,set:(k,C)=>{k.reacted=C}},metadata:I},c,l),Xt(this,null,d,{kind:"accessor",name:"interactive",static:!1,private:!1,access:{has:(k)=>("interactive"in k),get:(k)=>k.interactive,set:(k,C)=>{k.interactive=C}},metadata:I},D,H),Xt(this,null,J,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(k)=>("lightTheme"in k),get:(k)=>k.lightTheme,set:(k,C)=>{k.lightTheme=C}},metadata:I},x,y),Xt(null,i={value:e},t,{kind:"class",name:e.name,metadata:I},null,s),L=e=i.value,I)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:I})}static styles=F`
		:host > *:first-child {
			border-radius: 0.5rem;
			cursor: pointer;
			flex-shrink: 0;
			margin-right: 0.25rem;
			margin-bottom: 0.25rem;
			user-select: none;
			transition: none 0.1s ease;
			transition-property: background-color, border-color;
			background-color: #2f3136;
			border: 1px solid transparent;
		}

		:host([light-theme]) > *:first-child {
			background-color: #f2f3f5;
		}

		:host > *:first-child:hover {
			background-color: #36393f;
			border-color: #fff2;
		}

		:host([light-theme]:not([reacted])) > *:first-child:hover {
			background-color: white;
			border-color: #0003;
		}

		:host([reacted]) > *:first-child {
			background-color: rgba(88, 101, 242, 0.15);
			border-color: #5865f2;
		}

		:host([light-theme][reacted]) > *:first-child {
			background-color: #e7e9fd;
		}

		:host .discord-reaction-inner {
			display: flex;
			align-items: center;
			padding: 0.125rem 0.375rem;
		}

		:host img {
			width: 1rem;
			height: 1rem;
			margin: 0.125rem 0;
			min-width: auto;
			min-height: auto;
			object-fit: contain;
			vertical-align: bottom;
		}

		:host .discord-reaction-count {
			font-size: 0.875rem;
			font-weight: 500;
			margin-left: 0.375rem;
			text-align: center;
			color: #b9bbbe;
		}

		:host([light-theme]) .discord-reaction-count {
			color: #4f5660;
		}

		:host([reacted]) .discord-reaction-count {
			color: #dee0fc;
		}

		:host([light-theme][reacted]) .discord-reaction-count {
			color: #5865f2;
		}
	`;#e=Ge(this,n,void 0);get emoji(){return this.#e}set emoji(I){this.#e=I}#t=(Ge(this,h),Ge(this,m,":emoji:"));get name(){return this.#t}set name(I){this.#t=I}#i=(Ge(this,o),Ge(this,_,1));get count(){return this.#i}set count(I){this.#i=I}#s=(Ge(this,f),Ge(this,c,!1));get reacted(){return this.#s}set reacted(I){this.#s=I}#a=(Ge(this,l),Ge(this,D,!1));get interactive(){return this.#a}set interactive(I){this.#a=I}#r=(Ge(this,H),Ge(this,x,!1));get lightTheme(){return this.#r}set lightTheme(I){this.#r=I}render(){return g`<div class="discord-reaction-inner" @click=${this.handleReactionClick} @keydown=${this.handleReactionClick}>
			${P(this.emoji?.includes("http")||this.emoji?.startsWith("/")||this.emoji?.startsWith("./"),()=>g`<img src=${Q(this.emoji)} alt=${Q(this.name)} draggable="false" />`,()=>g`<span>${this.emoji}</span>`)}
			<span class="discord-reaction-count">${this.count}</span>
		</div>`}handleReactionClick=(Ge(this,y),(I)=>{if(this.interactive){if(I.shiftKey)this.count--;else this.count++;if(this.count<=0)this.count=1}});static{Ge(e,s)}};return L=e})();var In=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},On=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Pn=(()=>{let t=[Z("discord-reactions")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(In(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			display: flex;
			-webkit-box-flex: 1;
			-ms-flex: 1 0 auto;
			flex: 1 0 auto;
			align-items: center;
			flex-wrap: wrap;
		}
	`;render(){return g`<slot></slot>`}static{On(e,s)}};return u=e})();var Oa=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Yi=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Nn=(()=>{let t=[Z("discord-spoiler")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[];var r=class extends a{static{e=this}static{let _=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean,reflect:!0})],v=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Oa(this,null,u,{kind:"accessor",name:"activated",static:!1,private:!1,access:{has:(f)=>("activated"in f),get:(f)=>f.activated,set:(f,p)=>{f.activated=p}},metadata:_},n,h),Oa(this,null,v,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(f)=>("lightTheme"in f),get:(f)=>f.lightTheme,set:(f,p)=>{f.lightTheme=p}},metadata:_},m,o),Oa(null,i={value:e},t,{kind:"class",name:e.name,metadata:_},null,s),r=e=i.value,_)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:_})}static styles=F`
		:host {
			background-color: #202225;
			border-radius: 3px;
			color: transparent;
			cursor: pointer;
		}

		:host([light-theme]) {
			background-color: #c4c9ce;
		}

		:host(:hover) {
			background-color: rgba(32, 34, 37, 0.8);
		}

		:host([light-theme]:hover) {
			background-color: #cfd3d7;
		}

		:host([activated]) {
			color: inherit;
			background-color: hsla(0, 0%, 100%, 0.1);
		}

		:host([light-theme][activated]) {
			background-color: #e5e5e5;
		}
	`;#e=Yi(this,n,!1);get activated(){return this.#e}set activated(_){this.#e=_}#t=(Yi(this,h),Yi(this,m,!1));get lightTheme(){return this.#t}set lightTheme(_){this.#t=_}render(){return g`<slot
			@click=${()=>{this.activated=!0}}
			@keydown=${()=>{this.activated=!0}}
		></slot>`}constructor(){super(...arguments);Yi(this,o)}static{Yi(e,s)}};return r=e})();var At=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Qi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},An=(()=>{let t=[Z("discord-string-select-menu")],i,s=[],e,a=q,u=[],n,h=[],v=[],m,o=[],r=[],_,f=[],p=[],c;var l=class extends a{static{e=this}static{let d=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(n=[b({type:Boolean,attribute:"disabled"})],m=[b({attribute:"placeholder"})],_=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],c=[rs({once:!1,capture:!0,passive:!0})],Qi(this,null,n,{kind:"accessor",name:"disabled",static:!1,private:!1,access:{has:(D)=>("disabled"in D),get:(D)=>D.disabled,set:(D,H)=>{D.disabled=H}},metadata:d},h,v),Qi(this,null,m,{kind:"accessor",name:"placeholder",static:!1,private:!1,access:{has:(D)=>("placeholder"in D),get:(D)=>D.placeholder,set:(D,H)=>{D.placeholder=H}},metadata:d},o,r),Qi(this,null,_,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(D)=>("lightTheme"in D),get:(D)=>D.lightTheme,set:(D,H)=>{D.lightTheme=H}},metadata:d},f,p),Qi(this,null,c,{kind:"method",name:"_onClick",static:!1,private:!1,access:{has:(D)=>("_onClick"in D),get:(D)=>D._onClick},metadata:d},null,u),Qi(null,i={value:e},t,{kind:"class",name:e.name,metadata:d},null,s),l=e=i.value,d)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:d})}static styles=F`
		.discord-string-select-menu {
			height: 36px;
			min-height: 36px;
			display: flex;
			align-items: center;
			justify-content: space-between;
			box-sizing: border-box;
			cursor: pointer;
			color: color-mix(in oklab, hsl(210 calc(1 * 9.1%) 87.1% / 1) 100%, black 0%);
			border: 1px solid;
			border-radius: 4px;
			background-color: color-mix(in oklab, hsl(225 calc(1 * 6.3%) 12.5% / 1) 100%, black 0%);
			border-color: color-mix(in oklab, hsl(225 calc(1 * 6.3%) 12.5% / 1) 100%, black 0%);
			padding: 8px !important;
			width: 90%;
			max-width: 400px;
			margin-right: 16px;
			transition: border 0.2s ease;
			font-weight: 500;
		}

		:host([light-theme]) .discord-string-select-menu {
			background-color: #ebebeb !important;
			border-color: #b5b5b5 !important;
			border: 1px solid;
			color: #2e3338;
		}

		:host([light-theme]) .discord-string-select-menu-option-slot {
			background-color: #ebebeb !important;
			border-color: #b5b5b5 !important;
			border: 1px solid;
			color: #2e3338;
		}

		.discord-string-select-menu-option-slot {
			overflow-y: auto;
			overflow-x: hidden;
			color: currentColor;
			border: none;
			border-top-left-radius: 0px;
			border-top-right-radius: 0px;
			border-color: color-mix(in oklab, hsl(225 calc(1 * 6.3%) 12.5% / 1) 100%, black 0%);
			background-color: color-mix(in oklab, hsl(220 calc(1 * 6.5%) 18% / 1) 100%, black 0%);
			cursor: pointer;
			box-sizing: border-box;
			border-radius: 4px;
			gap: 10px;
			display: block;
			max-height: 190px;
			position: absolute;
			width: 90%;
			max-width: 400px;
			z-index: 1002;
		}

		.discord-string-select-menu-option-slot::-webkit-scrollbar {
			width: 5px;
			background-color: transparent;
		}

		.discord-string-select-menu-option-slot::-webkit-scrollbar-track {
			background-color: transparent;
		}

		.discord-string-select-menu-option-slot::-webkit-scrollbar-thumb {
			border-radius: 10px;
			background-color: rgba(0, 0, 0, 0.3);
		}

		.discord-string-select-menu-label {
			width: 100%;
		}

		.discord-string-select-inside-menu {
			padding: 8px 8px 8px 12px;
			display: flex;
			align-items: center;
			justify-content: space-between;
		}

		.discord-string-select-menu-hidden {
			display: none;
		}

		.discord-string-select-menu-disabled {
			cursor: not-allowed !important;
			opacity: 0.5;
		}

		.discord-string-select-inside-menu:hover {
			border-color: black;
			cursor: pointer;
		}

		.discord-string-select-menu-rotated {
			transform: rotate(-180deg);
		}

		.discord-expand-more-icon {
			margin-left: auto;
		}
	`;#e=(At(this,u),At(this,h,void 0));get disabled(){return this.#e}set disabled(d){this.#e=d}#t=(At(this,v),At(this,o,"Make a selection"));get placeholder(){return this.#t}set placeholder(d){this.#t=d}#i=(At(this,r),At(this,f,!1));get lightTheme(){return this.#i}set lightTheme(d){this.#i=d}render(){return g`
			<label
				class="${ue({"discord-string-select-menu-label":!0,"discord-string-select-menu":!0,"discord-string-select-menu-disabled":this.disabled})}"
			>
				<span>${this.placeholder}</span> ${di({class:"discord-expand-more-icon"})}
				<span class="discord-string-select-menu-hidden"><input type="checkbox" @click=${this._onClick} /></span>
			</label>
			<div class="discord-string-select-menu-option-slot discord-string-select-menu-hidden"><slot></slot></div>
		`}_onClick(){let d=this.shadowRoot?.querySelectorAll("svg.discord-expand-more-icon").item(0),D=this.shadowRoot?.querySelectorAll("div.discord-string-select-menu-option-slot").item(0);if(this.shadowRoot?.querySelectorAll("label.discord-string-select-menu").item(0)?.className.includes("discord-string-select-menu-disabled"))return;if(D?.className.includes("discord-string-select-menu-hidden"))D?.setAttribute("class","discord-string-select-menu-option-slot"),d?.setAttribute("class","discord-expand-more-icon discord-string-select-menu-rotated");else D?.setAttribute("class","discord-string-select-menu-option-slot discord-string-select-menu-hidden"),d?.setAttribute("class","discord-expand-more-icon")}constructor(){super(...arguments);At(this,p)}static{At(e,s)}};return l=e})();var Kt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Je=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Rn=(()=>{let t=[Z("discord-string-select-menu-option")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[];var L=class extends a{static{e=this}static{let I=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({reflect:!0,attribute:"emoji"})],v=[b({reflect:!0,attribute:"emoji-name"})],r=[b({attribute:"label"})],p=[b({attribute:"description"})],d=[b({reflect:!1,noAccessor:!0,attribute:!1})],J=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Kt(this,null,u,{kind:"accessor",name:"emoji",static:!1,private:!1,access:{has:(k)=>("emoji"in k),get:(k)=>k.emoji,set:(k,C)=>{k.emoji=C}},metadata:I},n,h),Kt(this,null,v,{kind:"accessor",name:"emojiName",static:!1,private:!1,access:{has:(k)=>("emojiName"in k),get:(k)=>k.emojiName,set:(k,C)=>{k.emojiName=C}},metadata:I},m,o),Kt(this,null,r,{kind:"accessor",name:"label",static:!1,private:!1,access:{has:(k)=>("label"in k),get:(k)=>k.label,set:(k,C)=>{k.label=C}},metadata:I},_,f),Kt(this,null,p,{kind:"accessor",name:"description",static:!1,private:!1,access:{has:(k)=>("description"in k),get:(k)=>k.description,set:(k,C)=>{k.description=C}},metadata:I},c,l),Kt(this,null,d,{kind:"accessor",name:"selectOption",static:!1,private:!1,access:{has:(k)=>("selectOption"in k),get:(k)=>k.selectOption,set:(k,C)=>{k.selectOption=C}},metadata:I},D,H),Kt(this,null,J,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(k)=>("lightTheme"in k),get:(k)=>k.lightTheme,set:(k,C)=>{k.lightTheme=C}},metadata:I},x,y),Kt(null,i={value:e},t,{kind:"class",name:e.name,metadata:I},null,s),L=e=i.value,I)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:I})}static styles=F`
		label {
			display: flex;
			align-items: center;
			max-width: 400px;
			padding: 8px 8px 8px 12px;
			gap: 10px;
			font-size: small;
			cursor: pointer;
		}

		label:hover {
			background-color: rgba(255, 255, 255, 0.1);
		}

		:host([light-theme]) {
			background-color: #f2f3f5 !important;
			border-color: #d9d9d9 !important;
			color: #2e3338;
		}

		:host([light-theme]) label:hover {
			background-color: rgba(204, 204, 204, 2) !important;
		}

		.discord-string-select-menu-option-emoji {
			margin-right: 4px;
			object-fit: contain;
			width: 1.375em;
			height: 1.375em;
			vertical-align: bottom;
		}

		.discord-string-select-menu-option-ellipsis-text {
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		.discord-string-select-menu-option-hidden {
			display: none;
		}
	`;#e=Je(this,n,void 0);get emoji(){return this.#e}set emoji(I){this.#e=I}#t=(Je(this,h),Je(this,m,"emoji"));get emojiName(){return this.#t}set emojiName(I){this.#t=I}#i=(Je(this,o),Je(this,_,void 0));get label(){return this.#i}set label(I){this.#i=I}#s=(Je(this,f),Je(this,c,void 0));get description(){return this.#s}set description(I){this.#s=I}#a=(Je(this,l),Je(this,D,void 0));get selectOption(){return this.#a}set selectOption(I){this.#a=I}checkLabelIsProvided(){if(!this.label)throw new Ve("The label of option is required")}#r=(Je(this,H),Je(this,x,!1));get lightTheme(){return this.#r}set lightTheme(I){this.#r=I}render(){return this.checkLabelIsProvided(),g`
			<label>
				${P(this.emoji,()=>P(this.emoji?.includes("http")||this.emoji?.startsWith("/")||this.emoji?.startsWith("./"),()=>g`<img
								src=${this.emoji}
								alt=${Q(this.emojiName)}
								draggable="true"
								class="discord-string-select-menu-option-emoji"
							/>`,()=>g`<span class="discord-string-select-menu-option-emoji">${this.emoji}</span>`))}
				<div class="discord-string-select-menu-option-ellipsis-text">
					<div class="discord-string-select-menu-option-ellipsis-text">
						<strong>${this.label}</strong>
					</div>
					${P(this.description,()=>g`<span>${this.description}</span>`)}
				</div>
				<span class="discord-string-select-menu-option-hidden"><input type="checkbox" @click=${()=>this.selectOption?.()} /></span>
			</label>
		`}constructor(){super(...arguments);Je(this,y)}static{Je(e,s)}};return L=e})();var Wr=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Pa=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},Bn=(()=>{let t=[Z("discord-subscript")],i,s=[],e,a=q,u,n=[],h=[];var v=class extends a{static{e=this}static{let m=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Wr(this,null,u,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(o)=>("lightTheme"in o),get:(o)=>o.lightTheme,set:(o,r)=>{o.lightTheme=r}},metadata:m},n,h),Wr(null,i={value:e},t,{kind:"class",name:e.name,metadata:m},null,s),v=e=i.value,m)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:m})}static styles=F`
		small {
			display: block;
			color: color-mix(in oklab, hsl(214 calc(1 * 8.1%) 61.2% / 1) 100%, black 0%);
			font-size: 0.8125rem;
			line-height: 1.11719rem;
		}

		:host([light-theme]) > small {
			color: color-mix(in oklab, hsl(228 calc(1 * 5.2%) 38% / 1) 100%, black 0%);
		}
	`;#e=Pa(this,n,!1);get lightTheme(){return this.#e}set lightTheme(m){this.#e=m}render(){return g`
			<small>
				<span>
					<slot></slot>
				</span>
			</small>
		`}constructor(){super(...arguments);Pa(this,h)}static{Pa(e,s)}};return v=e})();var Un=j`
	<path d="M4 0L0 4V8L4 12L8 8V4L4 0ZM7 7.59L4 10.59L1 7.59V4.41L4 1.41L7 4.41V7.59Z" fill="currentColor" />
	<path d="M2 4.83V7.17L4 9.17L6 7.17V4.83L4 2.83L2 4.83Z" fill="currentColor" />
`;function Na(t={}){return g`<svg ${S(t)} aria-hidden="false" width="24" height="24" viewBox="0 0 8 12">${Un}</svg>`}var Fn=j`
	<path
		fill="#3ba55c"
		fill-rule="evenodd"
		d="M17.7163041 15.36645368c-.0190957.02699568-1.9039523 2.6680735-2.9957762 2.63320406-3.0676659-.09785935-6.6733809-3.07188394-9.15694343-5.548738C3.08002193 9.9740657.09772497 6.3791404 0 3.3061316v-.024746C0 2.2060575 2.61386252.3152347 2.64082114.2972376c.7110335-.4971705 1.4917101-.3149497 1.80959713.1372281.19320342.2744561 2.19712724 3.2811005 2.42290565 3.6489167.09884826.1608492.14714912.3554431.14714912.5702838 0 .2744561-.07975258.5770327-.23701117.8751101-.1527655.2902036-.65262318 1.1664385-.89862055 1.594995.2673396.3768148.94804468 1.26429792 2.351016 2.66357424 1.39173858 1.39027775 2.28923588 2.07641807 2.67002628 2.34187563.4302146-.2452108 1.3086162-.74238132 1.5972981-.89423205.5447887-.28682915 1.0907006-.31944893 1.4568885-.08661115.3459689.2182151 3.3383754 2.21027167 3.6225641 2.41611376.2695862.19234426.4144887.5399137.4144887.91672846 0 .2969525-.089862.61190215-.2808189.88523346"
	/>
`;function Aa(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Fn}</svg>`}var qn=j`
	<g fill="none" fill-rule="evenodd">
		<path
			fill="#99AAB5"
			d="M0 14.25V18h3.75L14.81 6.94l-3.75-3.75L0 14.25zM17.71 4.04c.39-.39.39-1.02 0-1.41L15.37.29c-.39-.39-1.02-.39-1.41 0l-1.83 1.83 3.75 3.75 1.83-1.83z"
		/>
		<path d="M0 0h18v18H0" />
	</g>
`;function Ra(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${qn}</svg>`}var Wn=j`
	<g fill="none" fill-rule="evenodd">
		<path d="M0 0h18v18H0z" />
		<path
			fill="#99AAB5"
			d="M3.2765961.00034226C6.344262.0982016 9.949977 3.0722262 12.43353953 5.54908026c2.48356254 2.47685405 5.4658595 6.07177934 5.56358447 9.14478814 0 1.1000741-2.61386252 2.9908969-2.64082114 3.008894-.7110335.4971705-1.4917101.3149497-1.80959713-.1372281-.19320342-.2744561-2.19712724-3.2811005-2.42290565-3.6489167-.09884826-.1608492-.14714912-.3554431-.14714912-.5702838 0-.2744561.07975258-.5770327.23701117-.8751101.1527655-.2902036.65262318-1.1664385.89862055-1.594995-.2673396-.3768148-.94804468-1.26429792-2.351016-2.66357424C8.3695281 6.8223767 7.4720308 6.1362364 7.0912404 5.87077883c-.4302146.2452108-1.3086162.74238132-1.5972981.89423205-.5447887.28682915-1.0907006.31944893-1.4568885.08661115C3.6910849 6.63340693.6986784 4.64135036.4144897 4.43550827.1449035 4.243164.000001 3.89559457.000001 3.5187798c0-.29695252.089862-.61190217.2808189-.88523348.0190957-.02699568 1.9039523-2.6680735 2.9957762-2.63320406z"
		/>
	</g>
`;function Ba(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Wn}</svg>`}var Zn=j`
	<path
		d="m16.908 8.39684-8.29587-8.295827-1.18584 1.184157 1.18584 1.18584-4.14834 4.1475v.00167l-1.18583-1.18583-1.185 1.18583 3.55583 3.55502-4.740831 4.74 1.185001 1.185 4.74083-4.74 3.55581 3.555 1.185-1.185-1.185-1.185 4.1475-4.14836h.0009l1.185 1.185z"
		fill="#b9bbbe"
	/>
`;function Ua(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Zn}</svg>`}var Yn=j`
	<path
		fill="#b9bbbe"
		fill-rule="evenodd"
		d="M1.575 9a2.25 2.25 0 0 0 0 3.18l.345.345c.128.128.323.15.488.075a2.25 2.25 0 0 1 3 3 .43.43 0 0 0 .06.48l.352.345a2.25 2.25 0 0 0 3.18 0l5.077-5.077a.75.75 0 0 1 1.02-1.02L16.425 9a2.25 2.25 0 0 0 0-3.18l-.345-.352a.42.42 0 0 0-.488-.06 2.25 2.25 0 0 1-3-3 .42.42 0 0 0-.068-.488l-.345-.345a2.25 2.25 0 0 0-3.18 0L7.671 2.903a.75.75 0 0 1-1.02 1.02zm7.508-4.725a.75.75 0 1 0-1.057 1.05l.517.525A.75.75 0 1 0 9.6 4.785l-.517-.525Zm2.063 2.063a.75.75 0 1 0-1.057 1.057l.517.525a.75.75 0 0 0 1.057-1.065l-.517-.525Zm2.063 2.063a.75.75 0 0 0-1.057 1.057l.517.525a.75.75 0 0 0 1.057-1.065l-.517-.525Z"
		clip-rule="evenodd"
	/>
`;function Fa(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Yn}</svg>`}var Qn=j`
	<path
		d="M10 0C4.486 0 0 4.486 0 10C0 15.515 4.486 20 10 20C15.514 20 20 15.515 20 10C20 4.486 15.514 0 10 0ZM9 4H11V11H9V4ZM10 15.25C9.31 15.25 8.75 14.691 8.75 14C8.75 13.31 9.31 12.75 10 12.75C10.69 12.75 11.25 13.31 11.25 14C11.25 14.691 10.69 15.25 10 15.25Z"
		fill-rule="evenodd"
		clip-rule="evenodd"
		fill="currentColor"
	/>
`;function qa(t={}){return g`<svg ${S(t)} aria-hidden="false" width="20" height="20" viewBox="0 0 20 20">${Qn}</svg>`}var Gn=j`
	<path
		xmlns="http://www.w3.org/2000/svg"
		d="M18.4 4L12 10.4L5.6 4L4 5.6L10.4 12L4 18.4L5.6 20L12 13.6L18.4 20L20 18.4L13.6 12L20 5.6L18.4 4Z"
		fill="#ed4245"
	/>
`;function Wa(t={}){return g`<svg ${S(t)} aria-hidden="false" width="20" height="20" viewBox="0 0 20 20">${Gn}</svg>`}var Jn=j`
	<path
		fill="currentColor"
		d="M5.43309 21C5.35842 21 5.30189 20.9325 5.31494 20.859L5.99991 17H2.14274C2.06819 17 2.01168 16.9327 2.02453 16.8593L2.33253 15.0993C2.34258 15.0419 2.39244 15 2.45074 15H6.34991L7.40991 9H3.55274C3.47819 9 3.42168 8.93274 3.43453 8.85931L3.74253 7.09931C3.75258 7.04189 3.80244 7 3.86074 7H7.75991L8.45234 3.09903C8.46251 3.04174 8.51231 3 8.57049 3H10.3267C10.4014 3 10.4579 3.06746 10.4449 3.14097L9.75991 7H15.7599L16.4523 3.09903C16.4625 3.04174 16.5123 3 16.5705 3H18.3267C18.4014 3 18.4579 3.06746 18.4449 3.14097L17.7599 7H21.6171C21.6916 7 21.7481 7.06725 21.7353 7.14069L21.4273 8.90069C21.4172 8.95811 21.3674 9 21.3091 9H17.4099L17.0495 11.04H15.05L15.4104 9H9.41035L8.35035 15H10.5599V17H7.99991L7.30749 20.901C7.29732 20.9583 7.24752 21 7.18934 21H5.43309Z"
	/>
	<path
		fill="currentColor"
		d="M13.4399 12.96C12.9097 12.96 12.4799 13.3898 12.4799 13.92V20.2213C12.4799 20.7515 12.9097 21.1813 13.4399 21.1813H14.3999C14.5325 21.1813 14.6399 21.2887 14.6399 21.4213V23.4597C14.6399 23.6677 14.8865 23.7773 15.0408 23.6378L17.4858 21.4289C17.6622 21.2695 17.8916 21.1813 18.1294 21.1813H22.5599C23.0901 21.1813 23.5199 20.7515 23.5199 20.2213V13.92C23.5199 13.3898 23.0901 12.96 22.5599 12.96H13.4399Z"
	/>
`;function Za(t={}){return g`<svg ${S(t)} aria-hidden="false" width="24" height="24" viewBox="0 0 24 24">${Jn}</svg>`}var Xn=j`
	<g fill="none" fill-rule="evenodd">
		<path d="M18 0H0v18h18z" />
		<path fill="#3ba55c" d="M0 8h14.2l-3.6-3.6L12 3l6 6-6 6-1.4-1.4 3.6-3.6H0" />
	</g>
`;function Ya(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Xn}</svg>`}var Kn=j`
	<g fill="none" fill-rule="evenodd" stroke="none" stroke-width="1">
		<path d="M18 0H0v18h18z" />
		<path fill="#ed4245" d="M3.8 8l3.6-3.6L6 3 0 9l6 6 1.4-1.4L3.8 10H18V8" />
	</g>
`;function Qa(t={}){return g`<svg ${S(t)} aria-hidden="false" width="18" height="18" viewBox="0 0 18 18">${Kn}</svg>`}var gi=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ht=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ec=(()=>{let t=[Z("discord-system-message")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[];var J=class extends a{static{e=this}static{let x=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:String})],v=[b({reflect:!0,attribute:"type"})],r=[b({type:Boolean,reflect:!0,attribute:"channel-name"})],p=[b({type:Boolean,reflect:!0,attribute:"has-thread"})],d=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],gi(this,null,u,{kind:"accessor",name:"timestamp",static:!1,private:!1,access:{has:(y)=>("timestamp"in y),get:(y)=>y.timestamp,set:(y,L)=>{y.timestamp=L}},metadata:x},n,h),gi(this,null,v,{kind:"accessor",name:"type",static:!1,private:!1,access:{has:(y)=>("type"in y),get:(y)=>y.type,set:(y,L)=>{y.type=L}},metadata:x},m,o),gi(this,null,r,{kind:"accessor",name:"channelName",static:!1,private:!1,access:{has:(y)=>("channelName"in y),get:(y)=>y.channelName,set:(y,L)=>{y.channelName=L}},metadata:x},_,f),gi(this,null,p,{kind:"accessor",name:"hasThread",static:!1,private:!1,access:{has:(y)=>("hasThread"in y),get:(y)=>y.hasThread,set:(y,L)=>{y.hasThread=L}},metadata:x},c,l),gi(this,null,d,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(y)=>("lightTheme"in y),get:(y)=>y.lightTheme,set:(y,L)=>{y.lightTheme=L}},metadata:x},D,H),gi(null,i={value:e},t,{kind:"class",name:e.name,metadata:x},null,s),J=e=i.value,x)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:x})}static styles=F`
		:host {
			color: #8e9297;
			display: flex;
			font-weight: 400;
			font-size: 1rem;
			font-family: 'gg sans', 'Noto Sans', Whitney, 'Helvetica Neue', Helvetica, Roboto, Arial, sans-serif;
			padding: 0px 1em;

			position: relative;
			word-wrap: break-word;
			-webkit-user-select: text;
			-moz-user-select: text;
			-ms-user-select: text;
			user-select: text;
			-webkit-box-flex: 0;
			-ms-flex: 0 0 auto;
			flex: 0 0 auto;
			padding-right: 0;
			min-height: 1.375rem;
			padding-right: 48px !important;
			margin-top: 1.0625rem;
		}

		:host([light-theme]) {
			color: #2e3338;
			border-color: #eceeef;
		}

		:host([channel-name]) {
			color: #fff;
		}

		:host([light-theme][channel-name]) {
			color: #060607;
		}

		:host([type='boost']) svg {
			color: #ff73fa;
		}

		:host([type='alert']) svg {
			color: #faa81a;
		}

		:host([type='error']) svg {
			color: #faa81a;
		}

		:host .discord-message-icon {
			margin-right: 16px;
			margin-top: 5px;
			min-width: 40px;
			display: flex;
			align-items: flex-start;
			justify-content: center;
		}

		:host .discord-message-icon svg {
			width: 16px;
			height: 16px;
		}

		:host .discord-message-timestamp {
			color: #72767d;
			font-size: 12px;
			margin-left: 3px;
		}

		:host([light-theme]) .discord-message-timestamp {
			color: #747f8d;
		}

		:host .discord-message-content {
			width: 100%;
			line-height: 160%;
			font-weight: normal;
			padding-top: 2px;
			display: flex;
			flex-direction: column;
		}

		:host .discord-message-content ::slotted(i) {
			font-style: normal;
			cursor: pointer;
			color: white;
			font-weight: 500;
		}

		:host([light-theme]) .discord-message-content ::slotted(i) {
			color: #060607;
		}

		:host .discord-message-content ::slotted(i:hover) {
			text-decoration: underline;
		}

		:host(:hover) {
			background-color: rgba(4, 4, 5, 0.07);
		}

		:host([light-theme]:hover) {
			background-color: rgba(6, 6, 7, 0.02);
		}

		:host([has-thread]):after {
			width: 2rem;
			left: 2.2rem;
			top: 1.75rem;
			border-left: 2px solid #4f545c !important;
			border-bottom: 2px solid #4f545c !important;
			border-bottom-left-radius: 8px !important;
			bottom: 29px;
			content: '';
			position: absolute;
		}

		:host([light-theme][has-thread]):after {
			border-color: #747f8d !important;
		}
	`;#e=ht(this,n,new Date);get timestamp(){return this.#e}set timestamp(x){this.#e=x}#t=(ht(this,h),ht(this,m,"join"));get type(){return this.#t}set type(x){this.#t=x}#i=(ht(this,o),ht(this,_,!1));get channelName(){return this.#i}set channelName(x){this.#i=x}#s=(ht(this,f),ht(this,c,!1));get hasThread(){return this.#s}set hasThread(x){this.#s=x}#a=(ht(this,l),ht(this,D,!1));get lightTheme(){return this.#a}set lightTheme(x){this.#a=x}checkType(){if(typeof this.type!=="string")throw TypeError("DiscordSystemMessage `type` prop must be a string.");else if(!["join","leave","call","missed-call","boost","edit","thread","pin","alert","error","upgrade"].includes(this.type))throw RangeError("DiscordSystemMessage `type` prop must be one of: 'join', 'leave', 'call', 'missed-call', 'boost', 'edit', 'thread', 'pin', 'alert', 'upgrade', 'error'")}willUpdate(){this.hasThread=Array.from(this.children).some((x)=>x.tagName.toLowerCase()==="discord-thread")}render(){return this.timestamp=Nt(this.timestamp),this.checkType(),g`<div class="discord-message-icon">
				${fi(this.type,[["join",()=>Ya()],["leave",()=>Qa()],["call",()=>Aa()],["missed-call",()=>Ba()],["edit",()=>Ra()],["boost",()=>Na()],["thread",()=>Za()],["pin",()=>Ua()],["alert",()=>qa()],["error",()=>Wa()],["upgrade",()=>Fa()]])}
			</div>
			<div class="discord-message-content">
				<span>
					<slot></slot>
					<span class="discord-message-timestamp">${this.timestamp}</span>
				</span>
				<slot name="reactions"></slot>
				<slot name="thread"></slot>
			</div>`}constructor(){super(...arguments);ht(this,H)}static{ht(e,s)}};return J=e})();var Ps=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ei=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},tc=(()=>{let t=[Z("discord-tenor-video")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[];var p=class extends a{static{e=this}static{let c=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b({type:Number})],r=[b({type:Number})],Ps(this,null,u,{kind:"accessor",name:"url",static:!1,private:!1,access:{has:(l)=>("url"in l),get:(l)=>l.url,set:(l,d)=>{l.url=d}},metadata:c},n,h),Ps(this,null,v,{kind:"accessor",name:"height",static:!1,private:!1,access:{has:(l)=>("height"in l),get:(l)=>l.height,set:(l,d)=>{l.height=d}},metadata:c},m,o),Ps(this,null,r,{kind:"accessor",name:"width",static:!1,private:!1,access:{has:(l)=>("width"in l),get:(l)=>l.width,set:(l,d)=>{l.width=d}},metadata:c},_,f),Ps(null,i={value:e},t,{kind:"class",name:e.name,metadata:c},null,s),p=e=i.value,c)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:c})}static styles=F`
		:host {
			color: #dcddde;
			display: flex;
			font-size: 13px;
			line-height: 150%;
			margin-bottom: 8px;
			margin-top: 8px;
		}

		.discord-tenor-video-wrapper {
			max-width: 169px;
			width: 100%;
			cursor: pointer;
			display: block;
			position: relative;
			-webkit-user-select: text;
			-moz-user-select: text;
			user-select: text;
			overflow: hidden;
			border-radius: 3px;
		}

		.discord-tenor-video {
			-webkit-box-align: center;
			-webkit-box-pack: center;
			align-items: center;
			border-radius: 0;
			cursor: pointer;
			display: flex;
			height: 100%;
			justify-content: center;
			max-height: 100%;
			width: 100%;
			left: 0px;
			top: 0px;
		}

		.discord-tenor-video-original-link {
			position: absolute;
			top: 0;
			right: 0;
			bottom: 0;
			left: 0;
			z-index: 1;
		}

		.discord-tenor-video-image-accessory {
			position: absolute;
			top: 6px;
			left: 6px;
			z-index: 3;
		}

		.discord-tenor-video-gif-tag {
			background-image: url('data:image/svg+xml;base64,PHN2ZyBmaWxsPSJub25lIiBoZWlnaHQ9IjIyIiB2aWV3Qm94PSIwIDAgMjkgMjIiIHdpZHRoPSIyOSIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIiB4bWxuczp4bGluaz0iaHR0cDovL3d3dy53My5vcmcvMTk5OS94bGluayI+PGNsaXBQYXRoIGlkPSJhIj48cGF0aCBkPSJtMCAwaDI5djIyaC0yOXoiLz48L2NsaXBQYXRoPjxnIGNsaXAtcGF0aD0idXJsKCNhKSI+PHBhdGggZD0ibTI2IDBoLTIzYy0xLjY1Njg1IDAtMyAxLjM0MzE1LTMgM3YxNmMwIDEuNjU2OSAxLjM0MzE1IDMgMyAzaDIzYzEuNjU2OSAwIDMtMS4zNDMxIDMtM3YtMTZjMC0xLjY1Njg1LTEuMzQzMS0zLTMtM3oiIGZpbGw9IiMyMDIyMjUiIGZpbGwtb3BhY2l0eT0iLjgiLz48ZyBmaWxsPSIjZmZmIj48cGF0aCBkPSJtOC4wMTcyNSAxNi4yMDU0Yy0uODQxIDAtMS41ODUzNC0uMjE3NS0yLjIzMy0uNjUyNS0uNjQ3NjctLjQzNS0xLjE1MDM0LTEuMDQ0LTEuNTA4LTEuODI3LS4zNTc2Ny0uNzkyNi0uNTM2NS0xLjcwMTMtLjUzNjUtMi43MjYgMC0xLjAxNDk3LjE4ODUtMS45MTM5Ny41NjU1LTIuNjk2OTcuMzg2NjYtLjc4My45NDI1LTEuMzk2ODMgMS42Njc1LTEuODQxNS43MzQ2Ni0uNDQ0NjYgMS42MDk1LS42NjcgMi42MjQ1LS42NjcuODYwMzMgMCAxLjYyODg1LjE4MzY3IDIuMzA1NDUuNTUxLjY4NjQuMzY3MzQgMS4yMDM1Ljg4NDUgMS41NTE1IDEuNTUxNWwtMS42Mzg1IDEuMTc0NWMtLjQ5My0uOTA4NjYtMS4yMjc2Mi0xLjM2My0yLjIwMzk1LTEuMzYzLS44ODkzNCAwLTEuNTcwODQuMjktMi4wNDQ1Ljg3LS40NzM2Ny41NzAzNC0uNzEwNSAxLjM3NzUtLjcxMDUgMi40MjE0NyAwIDEuMDUzNy4yMzY4MyAxLjg2NTcuNzEwNSAyLjQzNi40NzM2Ni41NzA0IDEuMTU1MTYuODU1NSAyLjA0NDUuODU1NS4zOTYzMyAwIC43NTg4My0uMDcyNSAxLjA4NzUtLjIxNzUuMzM4MzUtLjE1NDYuNTk5MzUtLjM2MjUuNzgyOTUtLjYyMzV2LTEuMjQ3aC0yLjMwNTQ1di0xLjg4NWg0LjM2NDQ1djUuNjg0aC0xLjcxMWwtLjI3NTUtLjk1N2MtLjU3MDI5Ljc3MzQtMS40MTYxMiAxLjE2LTIuNTM3NDUgMS4xNnoiLz48cGF0aCBkPSJtMTYuNTQ0NCAxNi4wMDI0aC0yLjExN3YtMTAuMDA0OTdoMi4xMTd6Ii8+PHBhdGggZD0ibTIwLjY5MzMgMTYuMDAyNGgtMi4xMTd2LTEwLjAwNDk3aDYuNjg0NXYxLjkxNGgtNC41Njc1djIuMzc3OTdoMy43MTJ2MS45MTRoLTMuNzEyeiIvPjwvZz48L2c+PC9zdmc+');
			width: 29px;
			height: 22px;
		}
	`;#e=ei(this,n,void 0);get url(){return this.#e}set url(c){this.#e=c}#t=(ei(this,h),ei(this,m,void 0));get height(){return this.#t}set height(c){this.#t=c}#i=(ei(this,o),ei(this,_,void 0));get width(){return this.#i}set width(c){this.#i=c}render(){return g`
			<div class="discord-tenor-video-wrapper" height=${Q(this.height)} width=${Q(this.width)}>
				<a target="_blank" class="discord-tenor-video-original-link" href=${Q(this.url)}> </a>
				<video
					autoplay
					muted
					loop
					preload="auto"
					src=${Q(this.url)}
					class="discord-tenor-video"
					height=${Q(this.height)}
					width=${Q(this.width)}
				></video>
				<div class="discord-tenor-video-image-accessory">
					<div class="discord-tenor-video-gif-tag"></div>
				</div>
			</div>
		`}constructor(){super(...arguments);ei(this,f)}static{ei(e,s)}};return p=e})();var Ns=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ti=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},ic=(()=>{let t=[Z("discord-thread")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[];var p=class extends a{static{e=this}static{let c=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],Ns(this,null,u,{kind:"accessor",name:"name",static:!1,private:!1,access:{has:(l)=>("name"in l),get:(l)=>l.name,set:(l,d)=>{l.name=d}},metadata:c},n,h),Ns(this,null,v,{kind:"accessor",name:"cta",static:!1,private:!1,access:{has:(l)=>("cta"in l),get:(l)=>l.cta,set:(l,d)=>{l.cta=d}},metadata:c},m,o),Ns(this,null,r,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(l)=>("lightTheme"in l),get:(l)=>l.lightTheme,set:(l,d)=>{l.lightTheme=d}},metadata:c},_,f),Ns(null,i={value:e},t,{kind:"class",name:e.name,metadata:c},null,s),p=e=i.value,c)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:c})}static styles=F`
		:host {
			background-color: #2f3136;
			border-radius: 4px;
			cursor: pointer;
			margin-top: 8px;
			max-width: 480px;
			min-width: 0;
			padding: 8px;
			display: inline-flex;
			width: fit-content;
			flex-direction: column;
		}

		:host([light-theme]) {
			background-color: #f2f3f5;
		}

		:host .discord-thread-top {
			display: flex;
		}

		:host .discord-thread-bottom {
			font-size: 0.875rem;
			line-height: 1.125rem;
			align-items: center;
			color: #b9bbbe;
			display: flex;
			margin-top: 2px;
			white-space: nowrap;
		}

		:host([light-theme]) .discord-thread-bottom {
			color: #4f5660;
		}

		:host .discord-thread-name {
			font-size: 0.875rem;
			font-weight: 600;
			line-height: 1.125rem;
			color: white;
			margin-right: 8px;
			overflow: hidden;
			text-overflow: ellipsis;
			white-space: nowrap;
		}

		:host([light-theme]) .discord-thread-name {
			color: #060607;
		}

		:host .discord-thread-cta {
			color: #00aff4;
			flex-shrink: 0;
			font-size: 0.875rem;
			font-weight: 600;
			line-height: 1.125rem;
		}

		:host .discord-thread-cta:hover {
			text-decoration: underline;
		}

		.discord-thread:hover .discord-thread-cta {
			text-decoration: underline;
		}
	`;#e=ti(this,n,"Thread");get name(){return this.#e}set name(c){this.#e=c}#t=(ti(this,h),ti(this,m,"See Thread"));get cta(){return this.#t}set cta(c){this.#t=c}#i=(ti(this,o),ti(this,_,!1));get lightTheme(){return this.#i}set lightTheme(c){this.#i=c}render(){return g`
			<div class="discord-thread-top">
				<span class="discord-thread-name">${this.name}</span>
				<span class="discord-thread-cta" aria-hidden="true"> ${this.cta} › </span>
			</div>
			<span class="discord-thread-bottom">
				<slot></slot>
			</span>
		`}constructor(){super(...arguments);ti(this,f)}static{ti(e,s)}};return p=e})();var dt=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ee=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},sc=(()=>{let t=[Z("discord-thread-message")],i,s=[],e,a=q,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[],p,c=[],l=[],d,D=[],H=[],J,x=[],y=[],L,I=[],k=[],C,R=[],ae=[],fe,W=[],E=[],oe,ee=[],G=[];var ne=class extends a{static{e=this}static{let B=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[b()],p=[b({type:Boolean})],d=[b({type:Boolean})],J=[b({type:Boolean})],L=[b({type:Boolean})],C=[b({attribute:"role-color"})],fe=[b({attribute:"relative-timestamp"})],oe=[se({context:ce}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],dt(this,null,u,{kind:"accessor",name:"profile",static:!1,private:!1,access:{has:(w)=>("profile"in w),get:(w)=>w.profile,set:(w,T)=>{w.profile=T}},metadata:B},n,h),dt(this,null,v,{kind:"accessor",name:"author",static:!1,private:!1,access:{has:(w)=>("author"in w),get:(w)=>w.author,set:(w,T)=>{w.author=T}},metadata:B},m,o),dt(this,null,r,{kind:"accessor",name:"avatar",static:!1,private:!1,access:{has:(w)=>("avatar"in w),get:(w)=>w.avatar,set:(w,T)=>{w.avatar=T}},metadata:B},_,f),dt(this,null,p,{kind:"accessor",name:"bot",static:!1,private:!1,access:{has:(w)=>("bot"in w),get:(w)=>w.bot,set:(w,T)=>{w.bot=T}},metadata:B},c,l),dt(this,null,d,{kind:"accessor",name:"server",static:!1,private:!1,access:{has:(w)=>("server"in w),get:(w)=>w.server,set:(w,T)=>{w.server=T}},metadata:B},D,H),dt(this,null,J,{kind:"accessor",name:"verified",static:!1,private:!1,access:{has:(w)=>("verified"in w),get:(w)=>w.verified,set:(w,T)=>{w.verified=T}},metadata:B},x,y),dt(this,null,L,{kind:"accessor",name:"edited",static:!1,private:!1,access:{has:(w)=>("edited"in w),get:(w)=>w.edited,set:(w,T)=>{w.edited=T}},metadata:B},I,k),dt(this,null,C,{kind:"accessor",name:"roleColor",static:!1,private:!1,access:{has:(w)=>("roleColor"in w),get:(w)=>w.roleColor,set:(w,T)=>{w.roleColor=T}},metadata:B},R,ae),dt(this,null,fe,{kind:"accessor",name:"relativeTimestamp",static:!1,private:!1,access:{has:(w)=>("relativeTimestamp"in w),get:(w)=>w.relativeTimestamp,set:(w,T)=>{w.relativeTimestamp=T}},metadata:B},W,E),dt(this,null,oe,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(w)=>("lightTheme"in w),get:(w)=>w.lightTheme,set:(w,T)=>{w.lightTheme=T}},metadata:B},ee,G),dt(null,i={value:e},t,{kind:"class",name:e.name,metadata:B},null,s),ne=e=i.value,B)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:B})}static styles=F`
		:host {
			height: 18px;
			min-width: 0;
			display: flex;
			align-items: center;
			font-size: 0.875rem;
			line-height: 1.125rem;
		}

		:host .discord-thread-message-avatar {
			margin-right: 8px;
			flex: 0 0 auto;
			width: 16px;
			height: 16px;
			border-radius: 50%;
			user-select: none;
		}

		:host .discord-thread-message-username {
			flex-shrink: 0;
			font-size: inherit;
			line-height: inherit;
			margin-right: 0.25rem;
			opacity: 0.64;
			color: white;
			display: inline;
			vertical-align: baseline;
			position: relative;
			overflow: hidden;
		}

		:host([light-theme]) .discord-thread-message-username {
			color: #060607;
		}

		:host .discord-application-tag {
			background-color: #5865f2;
			color: #fff;
			font-size: 0.65em;
			margin-right: 5px;
			border-radius: 3px;
			line-height: 100%;
			text-transform: uppercase;
			display: flex;
			align-items: center;
			height: 0.9375rem;
			padding: 0 0.275rem;
			margin-top: 0.075em;
			border-radius: 0.1875rem;
		}

		:host .discord-application-tag-verified {
			display: inline-block;
			width: 0.9375rem;
			height: 0.9375rem;
			margin-left: -0.25rem;
		}

		:host .discord-thread-message-content {
			display: flex;
			align-items: baseline;
		}

		:host .discord-message-edited {
			color: #72767d;
			font-size: 10px;
			margin-left: 5px;
		}

		:host .discord-thread-message-timestamp {
			color: #72767d;
			flex-shrink: 0;
			margin-left: 8px;
			font-size: 0.875rem;
			line-height: 1.125rem;
		}

		:host([light-theme]) .discord-thread-message-timestamp,
		:host([light-theme]) .discord-message-edited {
			color: #747f8d;
		}
	`;#e=Ee(this,n,void 0);get profile(){return this.#e}set profile(B){this.#e=B}#t=(Ee(this,h),Ee(this,m,"User"));get author(){return this.#t}set author(B){this.#t=B}#i=(Ee(this,o),Ee(this,_,void 0));get avatar(){return this.#i}set avatar(B){this.#i=B}#s=(Ee(this,f),Ee(this,c,!1));get bot(){return this.#s}set bot(B){this.#s=B}#a=(Ee(this,l),Ee(this,D,!1));get server(){return this.#a}set server(B){this.#a=B}#r=(Ee(this,H),Ee(this,x,!1));get verified(){return this.#r}set verified(B){this.#r=B}#o=(Ee(this,y),Ee(this,I,!1));get edited(){return this.#o}set edited(B){this.#o=B}#l=(Ee(this,k),Ee(this,R,void 0));get roleColor(){return this.#l}set roleColor(B){this.#l=B}#n=(Ee(this,ae),Ee(this,W,"1m ago"));get relativeTimestamp(){return this.#n}set relativeTimestamp(B){this.#n=B}#c=(Ee(this,E),Ee(this,ee,!1));get lightTheme(){return this.#c}set lightTheme(B){this.#c=B}resolveAvatar(B){return He[B]??B??He.default}render(){let B={author:this.author,bot:this.bot,verified:this.verified,server:this.server,roleColor:this.roleColor},w=Reflect.get(it,this.profile)??{},T={...B,...w,avatar:this.resolveAvatar(w.avatar??this.avatar)};return g`<img src=${Q(T.avatar)} class="discord-thread-message-avatar" alt=${Q(T.author)} />
			${P(T.bot&&!T.server,()=>g`<span class="discord-application-tag"> ${T.verified?$e():null} App </span>`)}
			${P(T.server&&!T.bot,()=>g`<span class="discord-application-tag">Server</span>`)}
			<span class="discord-thread-message-username" style=${Ne({color:T.roleColor})}> ${T.author} </span>
			<div class="discord-thread-message-content">
				<slot></slot>
				${P(this.edited,()=>g`<span class="discord-message-edited">(edited)</span>`)}
			</div>
			<span class="discord-thread-message-timestamp">${this.relativeTimestamp}</span>`}constructor(){super(...arguments);Ee(this,G)}static{Ee(e,s)}};return ne=e})();var ac=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},rc=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},oc=(()=>{let t=[Z("discord-time")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(ac(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n})}static styles=F`
		:host {
			white-space: nowrap;
			background-color: #ffffff0f;
			border-radius: 3px;
			padding: 0 2px;
		}
	`;render(){return g`<slot></slot>`}static{rc(e,s)}};return u=e})();var lc=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},nc=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},cc=(()=>{let t=[Z("discord-underlined")],i,s=[],e,a=q;var u=class extends a{static{e=this}static{let n=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(lc(null,i={value:e},t,{kind:"class",name:e.name,metadata:n},null,s),u=e=i.value,n)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:n});nc(e,s)}render(){return g`
			<u>
				<slot></slot>
			</u>
		`}};return u=e})();var Zr=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},Ga=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},hc=(()=>{let t=[Z("discord-unordered-list")],i,s=[],e,a=q,u,n=[],h=[];var v=class extends a{static{e=this}static{let m=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b({type:Boolean,reflect:!0})],Zr(this,null,u,{kind:"accessor",name:"nested",static:!1,private:!1,access:{has:(o)=>("nested"in o),get:(o)=>o.nested,set:(o,r)=>{o.nested=r}},metadata:m},n,h),Zr(null,i={value:e},t,{kind:"class",name:e.name,metadata:m},null,s),v=e=i.value,m)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:m})}static styles=F`
		:host > ul {
			list-style-image: initial;
			list-style: disc;
			list-style-position: outside;
			margin: 4px 0 0 16px;
			padding: 0px;
		}

		:host([nested]) > ul {
			list-style: circle;
		}
	`;#e=Ga(this,n,!1);get nested(){return this.#e}set nested(m){this.#e=m}checkChildren(){if(!Array.from(this.children).every((o)=>{let r=o.tagName.toLowerCase();return r==="discord-list-item"||r==="discord-unordered-list"||r==="discord-ordered-list"}))throw new Ve("All direct children inside of a <discord-unordered-list> components must be one of <discord-unordered-list>, <discord-ordered-list>, or <discord-list-item>.")}willUpdate(){if(this.parentElement?.tagName.toLowerCase()==="discord-unordered-list"||this.parentElement?.tagName.toLowerCase()==="discord-ordered-list")this.nested=!0}render(){return this.checkChildren(),g`<ul>
			<slot></slot>
		</ul>`}constructor(){super(...arguments);Ga(this,h)}static{Ga(e,s)}};return v=e})();var dc=j`
	<path fill="currentColor" d="M4 6c0-1.1.9-2 2-2h3a1 1 0 0 0 0-2H6a4 4 0 0 0-4 4v3a1 1 0 0 0 2 0V6ZM4 18c0 1.1.9 2 2 2h3a1 1 0 1 1 0 2H6a4 4 0 0 1-4-4v-3a1 1 0 1 1 2 0v3ZM18 4a2 2 0 0 1 2 2v3a1 1 0 1 0 2 0V6a4 4 0 0 0-4-4h-3a1 1 0 1 0 0 2h3ZM20 18a2 2 0 0 1-2 2h-3a1 1 0 1 0 0 2h3a4 4 0 0 0 4-4v-3a1 1 0 1 0-2 0v3Z"></path>
`;function Ja(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="24" height="24" fill="none" viewBox="0 0 24 24">${dc}</svg>`}var mc=j`
	<path fill="currentColor" d="M6 4a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1H6ZM15 4a1 1 0 0 0-1 1v14a1 1 0 0 0 1 1h3a1 1 0 0 0 1-1V5a1 1 0 0 0-1-1h-3Z"></path>
`;function Xa(t={}){return g`<svg ${S(t)} aria-hidden="true" role="img" width="16" height="16" fill="none" viewBox="0 0 24 24">${mc}</svg>`}var As=function(t,i,s,e,a,u){function n(d){if(d!==void 0&&typeof d!=="function")throw TypeError("Function expected");return d}var h=e.kind,v=h==="getter"?"get":h==="setter"?"set":"value",m=!i&&t?e.static?t:t.prototype:null,o=i||(m?Object.getOwnPropertyDescriptor(m,e.name):{}),r,_=!1;for(var f=s.length-1;f>=0;f--){var p={};for(var c in e)p[c]=c==="access"?{}:e[c];for(var c in e.access)p.access[c]=e.access[c];p.addInitializer=function(d){if(_)throw TypeError("Cannot add initializers after decoration has completed");u.push(n(d||null))};var l=(0,s[f])(h==="accessor"?{get:o.get,set:o.set}:o[v],p);if(h==="accessor"){if(l===void 0)continue;if(l===null||typeof l!=="object")throw TypeError("Object expected");if(r=n(l.get))o.get=r;if(r=n(l.set))o.set=r;if(r=n(l.init))a.unshift(r)}else if(r=n(l))if(h==="field")a.unshift(r);else o[v]=r}if(m)Object.defineProperty(m,e.name,o);_=!0},ii=function(t,i,s){var e=arguments.length>2;for(var a=0;a<i.length;a++)s=e?i[a].call(t,s):i[a].call(t);return e?s:void 0},pc=(()=>{let t=[Z("discord-video-attachment")],i,s=[],e,a=cs,u,n=[],h=[],v,m=[],o=[],r,_=[],f=[];var p=class extends a{static{e=this}static{let c=typeof Symbol==="function"&&Symbol.metadata?Object.create(a[Symbol.metadata]??null):void 0;if(u=[b()],v=[b()],r=[se({context:ce,subscribe:!0}),b({type:Boolean,reflect:!0,attribute:"light-theme"})],As(this,null,u,{kind:"accessor",name:"href",static:!1,private:!1,access:{has:(l)=>("href"in l),get:(l)=>l.href,set:(l,d)=>{l.href=d}},metadata:c},n,h),As(this,null,v,{kind:"accessor",name:"poster",static:!1,private:!1,access:{has:(l)=>("poster"in l),get:(l)=>l.poster,set:(l,d)=>{l.poster=d}},metadata:c},m,o),As(this,null,r,{kind:"accessor",name:"lightTheme",static:!1,private:!1,access:{has:(l)=>("lightTheme"in l),get:(l)=>l.lightTheme,set:(l,d)=>{l.lightTheme=d}},metadata:c},_,f),As(null,i={value:e},t,{kind:"class",name:e.name,metadata:c},null,s),p=e=i.value,c)Object.defineProperty(e,Symbol.metadata,{enumerable:!0,configurable:!0,writable:!0,value:c})}static styles=[ds,hs,ns,F`
			:host {
				display: grid;
				height: -moz-fit-content;
				height: fit-content;
				grid-auto-flow: row;
				grid-row-gap: 0.25rem;
				grid-template-columns: repeat(auto-fill, minmax(100%, 1fr));
				text-indent: 0;
				min-height: 0;
				min-width: 0;
				padding-top: 0.125rem;
				padding-bottom: 0.125rem;
				position: relative;

				--seek-before-width: 0%;
				--buffered-width: 0%;
				--volume-slider-opacity: 0;
			}

			:host .discord-button-download-attachment {
				top: 5px !important;
				right: 8px !important;
			}

			.discord-video-attachment-one-by-one-grid {
				max-width: 100%;
				border-radius: 8px;
				overflow: hidden;
				display: inline-block;
				width: -moz-fit-content;
				width: fit-content;
				max-height: 350px;
			}

			.discord-media-attachment-mosaic-item-media {
				overflow: hidden;
				align-items: start;
				justify-self: auto !important;
			}

			.discord-video-attachment-image-wrapper {
				display: block;
				max-height: inherit;
				margin: auto;
				width: 550px;
				height: 100%;
				flex: auto;
				position: relative;
				-webkit-user-select: text;
				-moz-user-select: text;
				user-select: text;
				overflow: hidden;
				border-radius: 3px;
			}

			.discord-video-attachment-loading-overlay {
				aspect-ratio: 1.74603 / 1;
				width: 100%;
				height: 100%;
			}

			.discord-video-attachment-wrapper {
				height: 100%;
				width: 100%;
				max-height: inherit;
				position: relative;
				overflow: hidden;
				border-radius: 3px;
				color: hsl(0 calc(1 * 0%) 100% / 1);
				-webkit-user-select: none;
				-moz-user-select: none;
				user-select: none;
				background-color: hsl(225 calc(1 * 6.3%) 12.5% / 1);
			}

			.discord-video-attachment-wrapper-light-theme.discord-video-attachment-wrapper {
				background-color: hsl(0 calc(1 * 0%) 97.6% / 1);
			}

			.discord-video-attachment-video-container {
				width: 100%;
				height: 100%;
				max-height: inherit;
				object-fit: cover;
				position: relative;
				display: block;
				-o-object-fit: cover;
				border-radius: 3px;
			}

			.discord-video-attachment-video-container::-webkit-media-controls-enclosure {
				display: none !important;
			}

			.discord-video-attachment-video-controls {
				position: absolute;
				left: 0;
				right: 0;
				bottom: -10px;
				padding-bottom: 10px;
				width: 100%;
				display: flex;
				align-items: center;
				background-color: hsl(0 calc(1 * 0%) 0% / 0.6);
				height: 32px;
			}

			.discord-video-attachment-video-button {
				margin-right: 8px;
			}

			.discord-video-attachment-control-icon {
				display: block;
				width: 24px;
				height: 24px;
				padding: 4px;
				cursor: pointer;
				flex: 0 0 auto;
				opacity: 0.6;
			}

			.discord-video-attachment-duration-time-wrapper {
				flex: 0 0 auto;
				margin: 4px;
				height: 12px;
			}

			.discord-video-attachment-duration-time-display {
				font-weight: 500;
				display: inline-block;
				font-family:
					'gg mono', 'Source Code Pro', Consolas, 'Andale Mono WT', 'Andale Mono', 'Lucida Console', 'Lucida Sans Typewriter',
					'DejaVu Sans Mono', 'Bitstream Vera Sans Mono', 'Liberation Mono', 'Nimbus Mono L', Monaco, 'Courier New', Courier, monospace;
				font-size: 12px;
				line-height: 12px;
				vertical-align: text-top;
			}

			.discord-video-attachment-duration-time-separator {
				margin: 0 2px;
			}

			.discord-video-attachment-full-screen-button {
				cursor: pointer;
				margin-right: 8px;
				width: auto;
				background: transparent;
				color: currentColor;
				border: 0;
				padding: 0;
				margin: 0;
				position: relative;
				display: flex;
				justify-content: center;
				align-items: center;
				box-sizing: border-box;
				border-radius: 3px;
				font-size: 14px;
				font-weight: 500;
				line-height: 16px;
				-webkit-user-select: none;
				-moz-user-select: none;
				user-select: none;
			}

			.discord-video-attachment-play-pause-pop {
				opacity: 0;
				transform: scale(2.5) translateZ(0px);
				position: absolute;
				top: 50%;
				left: 50%;
				margin-left: -23px;
				margin-top: -23px;
				padding: 12px;
				width: 24px;
				height: 24px;
				background-color: hsl(0 calc(1 * 0%) 0% / 0.6);
				color: hsl(0 calc(1 * 0%) 100% / 1);
				border-radius: 50%;
				pointer-events: none;
			}

			.discord-video-attachment-play-pause-pop-icon {
				width: 24px;
				height: 24px;
				display: block;
			}

			.discord-video-attachment-horizontal {
				width: 100%;
				display: flex;
				align-self: stretch;
			}

			.discord-video-attachment-media-bar-interaction {
				position: relative;
				flex: 1 1 auto;
				align-self: stretch;
				display: flex;
				align-items: center;
				cursor: pointer;
				margin: 0 7px;
			}

			@keyframes playPausePopIconKeyframes {
				0% {
					opacity: 0;
				}
				100% {
					opacity: 0;
				}
			}

			.discord-video-attachment-overlay-content-hidden {
				animation: playPausePopIconKeyframes 0.2s ease-in-out infinite;
			}
		`];#e=ii(this,n,void 0);get href(){return this.#e}set href(c){this.#e=c}#t=(ii(this,h),ii(this,m,void 0));get poster(){return this.#t}set poster(c){this.#t=c}#i=(ii(this,o),ii(this,_,!1));get lightTheme(){return this.#i}set lightTheme(c){this.#i=c}playPausePopAnimationContainerRef=(ii(this,f),_t());async handleFullScreenClicked(){if(this.mediaComponentRef.value)await this.mediaComponentRef.value.requestFullscreen()}handleHasStartedPlayingOrHasPaused(){if(this.playPausePopAnimationContainerRef.value)this.playPausePopAnimationContainerRef.value.classList.add("discord-video-attachment-overlay-content-hidden");globalThis.setTimeout(()=>{if(this.playPausePopAnimationContainerRef.value)this.playPausePopAnimationContainerRef.value.classList.remove("discord-video-attachment-overlay-content-hidden")},200)}render(){return g`<div class="discord-media-attachment-non-visual-media-item-container">
			<div class="discord-video-attachment-one-by-one-grid">
				<div class="discord-media-attachment-mosaic-item-media">
					<div class="discord-video-attachment-image-wrapper">
						<div class="discord-video-attachment-loading-overlay">
							<div
								class=${ue({"discord-video-attachment-wrapper":!0,"discord-video-attachment-wrapper-light-theme":this.lightTheme})}
							>
								<video
									${We(this.mediaComponentRef)}
									class="discord-video-attachment-video-container"
									playsinline
									height="315"
									preload="metadata"
									width="550"
									role="button"
									poster=${Q(this.poster)}
									@play=${this.handleHasStartedPlayingOrHasPaused}
									@pause=${this.handleHasStartedPlayingOrHasPaused}
									@progress=${this.displayBufferedAmount}
									@click=${this.handleClickPlayPauseIcon}
									@ended=${this.handleEnded}
								>
									<source src=${Q(this.href)} />
								</video>
								<div class="discord-video-attachment-video-controls">
									<div class="discord-media-attachment-controls" style="transform: translateY(0%)">
										<div
											class="discord-media-attachment-video-button"
											tabindex="0"
											aria-label="${this.isPlaying?"Pause":"Play"}"
											role="button"
											@click=${this.handleClickPlayPauseIcon}
											@keydown=${this.handleSpaceToPlayPause}
										>
											${P(this.hasEnded,()=>Pi({class:"discord-media-attachment-control-icon"}),()=>P(this.isPlaying,()=>Ii({class:"discord-media-attachment-control-icon"}),()=>Oi({class:"discord-media-attachment-control-icon"})))}
										</div>
										<div class="discord-media-attachment-duration-time-wrapper">
											<span role="status" class="discord-media-attachment-duration-time-display"
												>${this.currentPlaybackPosition}</span
											>
											<span
												role="separator"
												class="discord-media-attachment-duration-time-display discord-media-attachment-duration-time-separator"
												>/</span
											>
											<span class="discord-media-attachment-duration-time-display">${this.totalMediaDuration}</span>
										</div>
										<div class="discord-media-attachment-horizontal">
											<div class="discord-media-attachment-media-bar-interaction">
												<input
													type="range"
													${We(this.seekSliderRef)}
													class="discord-media-attachment-playback-control"
													@input=${this.handleSeekSliderInput}
													@change=${this.handleSeekSliderChange}
													max="100"
													value="0"
												/>
											</div>
										</div>
										<div class="discord-media-attachment-flex">
											<div class="discord-media-attachment-flex-container">
												<div ${We(this.volumeControlRef)} class="discord-media-attachment-button-slider">
													<div
														class="discord-media-attachment-volume-vertical"
														@mouseenter=${this.handleVolumeVerticalEnter}
														@mouseleave=${this.handleVolumeVerticalLeave}
													>
														<input
															${We(this.volumeControlInputRef)}
															type="range"
															class="discord-media-attachment-volume-slider"
															@input=${this.handleVolumeSliderInput}
															max="100"
															value="100"
														/>
													</div>
												</div>
												<button
													aria-label="Control volume"
													type="button"
													class="discord-media-attachment-button"
													@focus=${this.handleVolumeVerticalFocus}
													@blur=${this.handleVolumeVerticalBlur}
													@mouseover=${this.handleVolumeVerticalEnter}
													@mouseout=${this.handleVolumeVerticalLeave}
													@click=${this.handleClickMuteIcon}
												>
													<div class="discord-media-attachment-button-content">
														${P(this.currentVolume===0||this.isMuted,()=>Ri({class:"discord-media-attachment-button-control-icon"}),()=>P(this.currentVolume<=0.5,()=>Ai({class:"discord-media-attachment-button-control-icon"}),()=>Ni({class:"discord-media-attachment-button-control-icon"})))}
													</div>
												</button>
											</div>
										</div>
										<div>
											<button
												aria-label="Full screen"
												type="button"
												class="discord-media-attachment-button"
												@click=${this.handleFullScreenClicked}
											>
												<div class="discord-media-attachment-button-content">
													${Ja({class:"discord-media-attachment-button-control-icon"})}
												</div>
											</button>
										</div>
									</div>
								</div>
								<div class="discord-video-attachment-play-pause-pop">
									${Xa({class:"discord-video-attachment-play-pause-pop-icon"})}
								</div>
								<div ${We(this.playPausePopAnimationContainerRef)}></div>
							</div>
						</div>
					</div>
				</div>
			</div>
			<div class="discord-button-download-attachment">
				<a
					class="discord-link-download-attachment"
					aria-label="Download"
					href="${Q(this.href)}"
					rel="noreferrer noopener"
					target="_blank"
					role="button"
					tabindex="0"
				>
					${Qt()}
				</a>
			</div>
		</div>`}static{ii(e,s)}};return p=e})();
